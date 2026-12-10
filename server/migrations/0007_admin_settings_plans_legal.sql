-- 1. Update users table to support suspension
ALTER TABLE users ADD COLUMN is_suspended BOOLEAN NOT NULL DEFAULT FALSE;

-- 2. Global App Settings (System Tab)
CREATE TABLE app_settings (
    id INT PRIMARY KEY DEFAULT 1,
    app_name VARCHAR(100) NOT NULL DEFAULT 'NexGuard',
    tagline VARCHAR(200) NOT NULL DEFAULT 'Total Security Guard',
    support_email VARCHAR(255) NOT NULL DEFAULT 'support@nexguard.io',
    support_phone VARCHAR(50),
    contact_email VARCHAR(255) NOT NULL DEFAULT 'hello@nexguard.io',
    logo_url VARCHAR(255),
    favicon_url VARCHAR(255),
    trial_length_days INT NOT NULL DEFAULT 14,
    stripe_enabled BOOLEAN NOT NULL DEFAULT TRUE,
    mpesa_enabled BOOLEAN NOT NULL DEFAULT FALSE,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT one_row_only CHECK (id = 1)
);

-- Insert default settings
INSERT INTO app_settings (id) VALUES (1) ON CONFLICT DO NOTHING;

-- 3. Plans (Billing Tab)
CREATE TABLE plans (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name VARCHAR(50) NOT NULL,
    price DECIMAL(10, 2) NOT NULL,
    billing_cycle VARCHAR(20) NOT NULL CHECK (billing_cycle IN ('monthly', 'yearly', 'permanent')),
    stripe_price_id VARCHAR(100),
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Insert Default Free Plan
INSERT INTO plans (name, price, billing_cycle, stripe_price_id, is_active) 
VALUES ('Free', 0.00, 'permanent', NULL, TRUE);

-- Link subscriptions to plans
ALTER TABLE subscriptions ADD COLUMN plan_id UUID REFERENCES plans(id);

-- 4. Legal Documents (Legal Tab)
CREATE TABLE legal_documents (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    slug VARCHAR(50) UNIQUE NOT NULL, -- 'terms', 'privacy', 'trial_terms'
    title VARCHAR(100) NOT NULL,
    content TEXT NOT NULL,
    version VARCHAR(20) NOT NULL DEFAULT '1.0',
    is_published BOOLEAN NOT NULL DEFAULT FALSE,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);