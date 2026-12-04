-- A chat room. Who can see it is decided by room_members.
CREATE TABLE rooms (
    id          BIGSERIAL    PRIMARY KEY,
    name        TEXT         NOT NULL,
    created_by  BIGINT       NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at  TIMESTAMPTZ  NOT NULL DEFAULT now()
);

-- Which users are in which room. A user can be in many rooms, a room has many users.
CREATE TABLE room_members (
    room_id    BIGINT       NOT NULL REFERENCES rooms(id) ON DELETE CASCADE,
    user_id    BIGINT       NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    joined_at  TIMESTAMPTZ  NOT NULL DEFAULT now(),
    PRIMARY KEY (room_id, user_id)
);
