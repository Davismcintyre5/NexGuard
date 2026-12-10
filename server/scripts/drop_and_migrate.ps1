# Run this from the `nexguard/server` directory
Write-Host "⚠️  Dropping all tables in 'nexguard' database..." -ForegroundColor Red

# 1. Drop the schema
psql -U nexguard -d nexguard -c "DROP SCHEMA public CASCADE; CREATE SCHEMA public;"

# 2. Re-run migrations
Write-Host "🔄 Re-running migrations..." -ForegroundColor Yellow
sqlx migrate run

Write-Host "✅ Database reset complete." -ForegroundColor Green