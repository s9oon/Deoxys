-- One row per signed-in desktop. Only a SHA-256 hash of the token is stored,
-- so a database leak doesn't hand out working tokens.
CREATE TABLE sessions (
    id          BIGSERIAL    PRIMARY KEY,
    user_id     BIGINT       NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    token_hash  BYTEA        NOT NULL UNIQUE,
    created_at  TIMESTAMPTZ  NOT NULL DEFAULT now(),
    expires_at  TIMESTAMPTZ  NOT NULL DEFAULT now() + INTERVAL '30 days'
);
