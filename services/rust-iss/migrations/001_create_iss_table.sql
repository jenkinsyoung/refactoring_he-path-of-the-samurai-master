CREATE TABLE IF NOT EXISTS iss_fetch_log(
    id BIGSERIAL PRIMARY KEY,
    fetched_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    source_url TEXT NOT NULL,
    payload JSONB NOT NULL
);
