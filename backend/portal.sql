-- SPDX-License-Identifier: MPL-2.0
-- The publishing identity keeps its existing privileges. This schema is for intake only.
CREATE SCHEMA IF NOT EXISTS community;
CREATE TABLE IF NOT EXISTS community.editors (
    user_id text PRIMARY KEY, granted_at timestamptz NOT NULL DEFAULT now()
);
CREATE TABLE IF NOT EXISTS community.submissions (
    id uuid PRIMARY KEY,
    contributor text NOT NULL,
    edition text NOT NULL,
    version text NOT NULL,
    manifest jsonb NOT NULL,
    evidence text NOT NULL CHECK (length(evidence) BETWEEN 5 AND 2400),
    declared_at timestamptz NOT NULL DEFAULT now(),
    digest text NOT NULL CHECK (digest ~ '^[a-f0-9]{64}$'),
    bytes integer NOT NULL CHECK (bytes BETWEEN 1 AND 8388608),
    state text NOT NULL DEFAULT 'pending' CHECK (state IN
      ('pending','changes','rejected','approved','published','withdrawn')),
    decision text,
    reviewer text REFERENCES community.editors(user_id),
    decided_at timestamptz,
    published_revision bigint REFERENCES library.snapshots(revision),
    CHECK (manifest->>'id' = edition AND manifest->>'version' = version),
    CHECK ((state='published')=(published_revision IS NOT NULL)),
    CHECK (contributor IS DISTINCT FROM reviewer)
);
CREATE INDEX IF NOT EXISTS by_author ON community.submissions(contributor,declared_at DESC);
CREATE UNIQUE INDEX IF NOT EXISTS one_review ON community.submissions(edition)
    WHERE state IN ('pending','approved');
CREATE TABLE IF NOT EXISTS community.feedback (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    created_at timestamptz NOT NULL DEFAULT now(),
    message text NOT NULL CHECK(length(message) BETWEEN 5 AND 1800)
);
CREATE OR REPLACE VIEW community.current_editions AS
 SELECT edition_id, work_id, version, metadata->>'kind' AS kind, study_language
 FROM library.releases WHERE revision=(SELECT revision FROM library.latest);
-- A contributor may update their previously published edition. Initial curated IDs have no contributor.
CREATE OR REPLACE FUNCTION community.intake(uid text, item uuid, meta jsonb, evidence_text text,
   sha text, size_bytes integer) RETURNS text LANGUAGE plpgsql AS $$
DECLARE existing record;
BEGIN
    PERFORM pg_advisory_xact_lock(hashtext(uid));
    IF (SELECT count(*) FROM community.submissions WHERE contributor=uid
        AND declared_at > now() - interval '24 hours') >= 6 THEN RETURN 'quota'; END IF;
    IF EXISTS (SELECT FROM community.submissions WHERE edition=meta->>'id'
        AND state IN ('approved','pending')) THEN RETURN 'busy'; END IF;
    SELECT * INTO existing FROM community.current_editions WHERE edition_id=meta->>'id';
    IF FOUND THEN
        IF existing.kind <> meta->>'kind' OR existing.work_id <> meta->>'work'
           OR NOT EXISTS (SELECT FROM community.submissions WHERE contributor=uid AND state='published'
            AND edition=existing.edition_id AND version=existing.version) THEN RETURN 'reserved'; END IF;
    ELSIF EXISTS (SELECT FROM community.submissions WHERE edition=meta->>'id'
        AND contributor<>uid AND state='published') THEN RETURN 'reserved'; END IF;
    IF meta->>'kind'='translation' AND NOT EXISTS (SELECT FROM community.current_editions
        WHERE kind='book' AND study_language=meta->>'study_language' AND work_id=meta->>'work' AND edition_id=meta->>'translated_from')
        THEN RETURN 'source'; END IF;
    INSERT INTO community.submissions (id,contributor,edition,version,manifest,evidence,digest,bytes)
    VALUES(item,uid,meta->>'id',meta->>'version',meta,evidence_text,sha,size_bytes);
    RETURN 'ok';
EXCEPTION WHEN unique_violation THEN RETURN 'busy';
END $$;
REVOKE ALL ON FUNCTION community.intake(text,uuid,jsonb,text,text,integer) FROM PUBLIC;

-- Only a digest of the random Desk credential is stored. A code is consumed once.
CREATE TABLE IF NOT EXISTS community.desks (
    token text PRIMARY KEY CHECK(token ~ '^[a-f0-9]{64}$'),
    code text UNIQUE CHECK(code ~ '^[A-F0-9]{10}$'),
    contributor text,
    display_name text,
    expires_at timestamptz NOT NULL DEFAULT now()+interval '10 minutes',
    CHECK ((code IS NULL)=(contributor IS NOT NULL))
);
CREATE INDEX IF NOT EXISTS desks_expiry ON community.desks(expires_at);
