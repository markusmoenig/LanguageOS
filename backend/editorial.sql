-- SPDX-License-Identifier: MPL-2.0
-- The local reviewer alone can prepare reports and signed candidates.
CREATE TABLE IF NOT EXISTS community.publishers (
    user_id text PRIMARY KEY REFERENCES community.editors(user_id)
);
CREATE TABLE IF NOT EXISTS community.assessments (
    submission uuid PRIMARY KEY REFERENCES community.submissions(id),
    digest text NOT NULL CHECK(digest ~ '^[a-f0-9]{64}$'),
    bytes integer NOT NULL CHECK(bytes BETWEEN 1 AND 8388608),
    report text NOT NULL CHECK(length(report) BETWEEN 1 AND 30000),
    changes text NOT NULL CHECK(length(changes)<=16000),
    ready boolean NOT NULL,
    prepared_by text REFERENCES community.editors(user_id) NOT NULL,
    prepared_at timestamptz NOT NULL DEFAULT now()
);
CREATE TABLE IF NOT EXISTS community.approvals (
    submission uuid PRIMARY KEY REFERENCES community.submissions(id),
    digest text NOT NULL
);
CREATE TABLE IF NOT EXISTS library.candidates (
    submission uuid PRIMARY KEY REFERENCES community.assessments(submission),
    digest text NOT NULL,
    base_revision bigint NOT NULL REFERENCES library.snapshots(revision),
    document text NOT NULL CHECK(octet_length(document)<=8388608),
    archive text NOT NULL CHECK(archive ~ '^[a-f0-9]{64}$'),
    CHECK ((document::jsonb #>> '{catalog,revision}')::bigint IS NOT DISTINCT FROM base_revision+1)
);
CREATE TABLE IF NOT EXISTS community.dispatches (
    submission uuid PRIMARY KEY REFERENCES community.approvals(submission),
    revision bigint NOT NULL UNIQUE REFERENCES library.snapshots(revision),
    actor text NOT NULL REFERENCES community.publishers(user_id),
    released_at timestamptz
);
CREATE OR REPLACE VIEW community.review_queue AS
 SELECT s.*,coalesce(a.digest,s.digest) AS candidate_sha, a.report,a.changes,a.ready,a.prepared_at,
        c.base_revision,c.archive,d.revision AS dispatch_revision,d.released_at,
        (SELECT revision FROM library.latest) AS current_revision
   FROM community.submissions s LEFT JOIN community.assessments a ON a.submission=s.id
   LEFT JOIN library.candidates c ON c.submission=s.id
   LEFT JOIN community.dispatches d ON d.submission=s.id;

-- Approval and preparation lock the same submission before comparing its current digest.
CREATE OR REPLACE FUNCTION community.decide(item uuid, actor text, sha text, choice text, note text)
 RETURNS boolean LANGUAGE plpgsql SECURITY DEFINER SET search_path=pg_catalog,pg_temp AS $$
DECLARE s record; a record;
BEGIN
    SELECT * INTO s FROM community.submissions WHERE id=item AND state='pending' FOR UPDATE;
    IF NOT FOUND THEN RETURN false; END IF;
    IF choice='withdrawn' THEN
        IF actor<>s.contributor OR sha IS DISTINCT FROM s.digest THEN RETURN false; END IF;
        DELETE FROM library.candidates WHERE submission=item;
        DELETE FROM community.assessments WHERE submission=item;
        UPDATE community.submissions SET state=choice,decided_at=now() WHERE id=item;
        RETURN true;
    END IF;
    SELECT * INTO a FROM community.assessments WHERE submission=item;
    IF actor=s.contributor OR NOT EXISTS(SELECT FROM community.editors WHERE user_id=actor)
      OR choice NOT IN ('approved','changes','rejected') OR coalesce(length(trim(note)),0) NOT BETWEEN 3 AND 1500
      OR sha IS DISTINCT FROM coalesce(a.digest,s.digest) THEN RETURN false; END IF;
    IF choice='approved' THEN
        IF a.ready IS NOT TRUE THEN RETURN false; END IF;
        INSERT INTO community.approvals VALUES(item,sha);
    END IF;
    UPDATE community.submissions SET state=choice,reviewer=actor,decision=trim(note),decided_at=now() WHERE id=item;
    RETURN true;
END $$;

-- Only select an already signed document. The caller cannot supply catalog contents.
CREATE OR REPLACE FUNCTION community.start_release(item uuid, uid text, sha text)
 RETURNS TABLE(rev bigint, blob_hash text, edition_id text, done boolean)
 LANGUAGE plpgsql SECURITY DEFINER SET search_path=pg_catalog,pg_temp AS $$
DECLARE s record; c record; prior record; next_rev bigint;
BEGIN
    IF NOT EXISTS(SELECT FROM community.publishers WHERE user_id=uid) THEN RETURN; END IF;
    LOCK TABLE library.snapshots IN SHARE ROW EXCLUSIVE MODE;
    SELECT * INTO s FROM community.submissions WHERE id=item FOR UPDATE;
    IF NOT FOUND OR s.state NOT IN ('approved','published') OR s.contributor=uid THEN RETURN; END IF;
    SELECT x.* INTO c FROM library.candidates x JOIN community.approvals a USING(submission,digest)
        WHERE x.submission=item AND x.digest=sha;
    IF NOT FOUND THEN RETURN; END IF;
    SELECT * INTO prior FROM community.dispatches WHERE submission=item;
    IF FOUND THEN
        RETURN QUERY SELECT prior.revision,c.archive,s.edition,prior.released_at IS NOT NULL;
        RETURN;
    END IF;
    IF s.state<>'approved' OR c.base_revision<>(SELECT revision FROM library.latest)
      OR EXISTS(SELECT FROM community.dispatches WHERE released_at IS NULL) THEN RETURN; END IF;
    next_rev:=c.base_revision+1;
    INSERT INTO library.snapshots(revision,document,approved_by) VALUES(next_rev,c.document,uid);
    INSERT INTO community.dispatches(submission,revision,actor) VALUES(item,next_rev,uid);
    RETURN QUERY SELECT next_rev,c.archive,s.edition,false;
END $$;
CREATE OR REPLACE FUNCTION community.finish_release(item uuid, uid text, sha text, rev bigint)
 RETURNS boolean LANGUAGE plpgsql SECURITY DEFINER SET search_path=pg_catalog,pg_temp AS $$
BEGIN
    IF NOT EXISTS(SELECT FROM community.publishers WHERE user_id=uid) THEN RETURN false; END IF;
    UPDATE community.submissions SET state='published',published_revision=rev
        WHERE id=item AND contributor<>uid AND state IN ('approved','published')
        AND EXISTS(SELECT FROM community.dispatches d JOIN community.approvals a USING(submission)
            WHERE d.submission=item AND a.digest=sha AND d.revision=rev);
    IF NOT FOUND THEN RETURN false; END IF;
    UPDATE community.dispatches SET released_at=coalesce(released_at,now()) WHERE submission=item;
    RETURN true;
END $$;
REVOKE ALL ON FUNCTION community.decide(uuid,text,text,text,text),
    community.start_release(uuid,text,text), community.finish_release(uuid,text,text,bigint) FROM PUBLIC;
REVOKE UPDATE(state,decision,reviewer,decided_at) ON community.submissions FROM los_portal;
GRANT SELECT ON community.review_queue,community.publishers TO los_portal;
GRANT EXECUTE ON FUNCTION community.decide(uuid,text,text,text,text),
    community.start_release(uuid,text,text),community.finish_release(uuid,text,text,bigint) TO los_portal;

-- Called solely by the local preparation tool. An approval freezes the content.
CREATE OR REPLACE FUNCTION community.prepare_review(item uuid, uid text, prior_sha text, sha text,
    size_bytes integer, findings text, change_log text, usable boolean, base bigint, signed_doc text, archive_hash text)
 RETURNS boolean LANGUAGE plpgsql SET search_path=pg_catalog,pg_temp AS $$
DECLARE s record; old_sha text;
BEGIN
    SELECT * INTO s FROM community.submissions WHERE id=item FOR UPDATE;
    IF NOT FOUND OR s.state NOT IN ('pending','approved') OR s.contributor=uid
       OR NOT EXISTS(SELECT FROM community.editors WHERE user_id=uid)
       OR EXISTS(SELECT FROM community.dispatches WHERE submission=item) THEN RETURN false; END IF;
    SELECT digest INTO old_sha FROM community.assessments WHERE submission=item;
    IF coalesce(old_sha,s.digest) IS DISTINCT FROM prior_sha OR
       (sha<>s.digest AND trim(change_log)='') THEN RETURN false; END IF;
    IF s.state='approved' AND (NOT usable OR NOT EXISTS
       (SELECT FROM community.approvals WHERE submission=item AND digest=sha)) THEN RETURN false; END IF;
    IF usable AND (base IS DISTINCT FROM (SELECT revision FROM library.latest)
       OR NOT EXISTS(SELECT FROM jsonb_array_elements(signed_doc::jsonb #> '{catalog,resources}') r
          WHERE r->>'sha256'=archive_hash AND r->'meta'->>'id'=s.edition AND r->'meta'->>'version'=s.version))
       THEN RETURN false; END IF;
    INSERT INTO community.assessments(submission,digest,bytes,report,changes,ready,prepared_by)
        VALUES(item,sha,size_bytes,findings,change_log,usable,uid)
        ON CONFLICT(submission) DO UPDATE SET digest=sha,bytes=size_bytes,report=findings,
          changes=change_log,ready=usable,prepared_by=uid,prepared_at=now();
    DELETE FROM library.candidates WHERE submission=item;
    IF usable THEN INSERT INTO library.candidates VALUES(item,sha,base,signed_doc,archive_hash); END IF;
    RETURN true;
END $$;
REVOKE ALL ON FUNCTION community.prepare_review(uuid,text,text,text,integer,text,text,boolean,bigint,text,text) FROM PUBLIC;
