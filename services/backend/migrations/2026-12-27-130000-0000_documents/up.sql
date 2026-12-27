CREATE TYPE document_kind AS ENUM ('privacy', 'charter', 'photo');

-- Texts members read and answer, versioned: what someone agreed to must not
-- change afterwards. A published version is never edited nor deleted.
CREATE TABLE documents (
  id SERIAL PRIMARY KEY,
  kind document_kind NOT NULL,
  version INTEGER NOT NULL,
  -- Markdown.
  body TEXT NOT NULL,
  -- NULL for a draft. The current document of a kind is its highest published
  -- version.
  published_at TIMESTAMPTZ,
  CONSTRAINT documents_version_unique UNIQUE (kind, version)
);

-- At most one draft per kind.
CREATE UNIQUE INDEX documents_draft_unique ON documents (kind)
  WHERE published_at IS NULL;
