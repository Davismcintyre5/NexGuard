ALTER TABLE app_settings
    ADD COLUMN default_currency VARCHAR(3) NOT NULL DEFAULT 'USD'
        CHECK (default_currency IN ('USD', 'KES')),
    ADD COLUMN usd_to_kes NUMERIC(10, 4) NOT NULL DEFAULT 130.07
        CHECK (usd_to_kes > 0);
