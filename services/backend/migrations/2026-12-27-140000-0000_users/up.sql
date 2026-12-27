-- Authentik accounts. Authentik stays the source of truth: the username and the
-- email are copies.
CREATE TABLE users (
  id SERIAL PRIMARY KEY,
  authentik_id INTEGER NOT NULL UNIQUE,
  username VARCHAR(150) NOT NULL,
  email VARCHAR(254) NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
