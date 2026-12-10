CREATE TABLE downloads (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name VARCHAR(100) NOT NULL,
    platform VARCHAR(50) NOT NULL,
    version VARCHAR(50) NOT NULL,
    arch VARCHAR(50),
    link TEXT NOT NULL,
    size VARCHAR(50),
    min_os VARCHAR(50),
    release_notes TEXT,
    is_enabled BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);