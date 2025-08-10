CREATE TYPE job_status AS ENUM ('pending', 'printing', 'done');

CREATE TABLE IF NOT EXISTS jobs (
    id         SERIAL PRIMARY KEY,
    author     TEXT        NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    text       TEXT        NOT NULL,
    status     job_status  NOT NULL DEFAULT 'pending'
);