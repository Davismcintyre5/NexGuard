ALTER TABLE payments
    ADD COLUMN plan_id UUID REFERENCES plans(id),
    ADD COLUMN provider_ref VARCHAR(255);
