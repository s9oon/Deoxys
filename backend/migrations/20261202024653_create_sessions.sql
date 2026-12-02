-- Login sessions: one row per logged-in device.
-- The desktop app keeps the raw token; only its SHA-256 hash is stored here,
-- so a leaked database can't be used to log in.
CREATE TABLE sessions (
    token_hash  BYTEA        PRIMARY KEY,
    user_id     BIGINT       NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    created_at  TIMESTAMPTZ  NOT NULL DEFAULT now(),
    expires_at  TIMESTAMPTZ  NOT NULL
);

CREATE INDEX sessions_user_id_idx ON sessions (user_id);
