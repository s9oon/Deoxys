-- One row per message, always inside a room. Either a user wrote it or the AI did.
CREATE TABLE messages (
    id          BIGSERIAL    PRIMARY KEY,
    room_id     BIGINT       NOT NULL REFERENCES rooms(id) ON DELETE CASCADE,
    sender      TEXT         NOT NULL DEFAULT 'user' CHECK (sender IN ('user', 'ai')),
    user_id     BIGINT       REFERENCES users(id) ON DELETE CASCADE,
    body        TEXT         NOT NULL,
    created_at  TIMESTAMPTZ  NOT NULL DEFAULT now(),

    -- A user message must have an author; an AI message must not
    CHECK ((sender = 'user') = (user_id IS NOT NULL))
);

-- "Latest 50 messages in room X" reads straight from this index
CREATE INDEX messages_room_created_idx ON messages (room_id, created_at DESC);
