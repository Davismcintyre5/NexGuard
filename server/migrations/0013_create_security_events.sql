CREATE TABLE IF NOT EXISTS security_events (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID REFERENCES users(id) ON DELETE CASCADE,
    ip_address VARCHAR(45),
    threat_type VARCHAR(50),
    payload TEXT,
    created_at TIMESTAMPTZ DEFAULT NOW()
);-- Add migration script here
