-- SPDX-License-Identifier: MPL-2.0
-- One row per approved, signed snapshot. Keep the exact ordered JSON for signature checks.
CREATE SCHEMA IF NOT EXISTS library;

CREATE TABLE IF NOT EXISTS library.snapshots (
    revision bigint PRIMARY KEY CHECK (revision > 0),
    document text NOT NULL CHECK (octet_length(document) <= 8388608),
    approved_at timestamptz NOT NULL DEFAULT now(),
    approved_by text NOT NULL DEFAULT current_user,
    CHECK ((document::jsonb #>> '{catalog,revision}')::bigint IS NOT DISTINCT FROM revision),
    CHECK ((document::jsonb #>> '{catalog,schema}') IS NOT DISTINCT FROM '1'),
    CHECK (jsonb_typeof(document::jsonb #> '{catalog,resources}') IS NOT DISTINCT FROM 'array'),
    CHECK (jsonb_array_length(document::jsonb -> 'signature') IS NOT DISTINCT FROM 64)
);

CREATE OR REPLACE VIEW library.latest AS
    SELECT revision, document FROM library.snapshots ORDER BY revision DESC LIMIT 1;

CREATE OR REPLACE VIEW library.releases AS
    SELECT s.revision, r->'meta'->>'id' AS edition_id, r->'meta'->>'work' AS work_id,
           r->'meta'->>'study_language' AS study_language, r->'meta'->>'version' AS version,
           r->>'sha256' AS sha256, (r->>'bytes')::bigint AS bytes, r->'meta' AS metadata,
           r->'meta'->>'explanation_language' AS explanation_language,
           r->'meta'->>'translation_language' AS translation_language
      FROM library.snapshots s
      CROSS JOIN LATERAL jsonb_array_elements(s.document::jsonb #> '{catalog,resources}') r;
