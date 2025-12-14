CREATE INDEX IF NOT EXISTS ix_space_cache_source
    ON space_cache(source, fetched_at DESC);

CREATE TABLE IF NOT EXISTS space_cache(
    id BIGSERIAL PRIMARY KEY,
    source TEXT NOT NULL,
    fetched_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    payload JSONB NOT NULL
);
