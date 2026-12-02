-- Add migration script here
CREATE TABLE users (
    id          BIGSERIAL    PRIMARY KEY,
    google_sub  TEXT         NOT NULL UNIQUE,
    email       TEXT         NOT NULL,
    name        TEXT,
    avatar_url  TEXT,
    created_at  TIMESTAMPTZ  NOT NULL DEFAULT now()
);