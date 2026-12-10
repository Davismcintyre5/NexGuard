# =================================================================
# NexGuard - Interactive Admin Creator
# Run this from the `nexguard/server` directory: .\scripts\create_admin.ps1
# =================================================================

param (
    [string]$DbUser = "nexguard",
    [string]$DbName = "nexguard",
    [string]$DbHost = "localhost",
    [string]$DbPass = "nexguard_dev"
)

Write-Host "`n=== Create NexGuard Admin ===" -ForegroundColor Cyan
$Email = Read-Host "Enter Admin Email"
$Password = Read-Host "Enter Admin Password" -AsSecureString

$BSTR = [System.Runtime.InteropServices.Marshal]::SecureStringToBSTR($Password)
$PlainPassword = [System.Runtime.InteropServices.Marshal]::PtrToStringAuto($BSTR)
$Env:PGPASSWORD = $DbPass

Write-Host "Generating secure Argon2 hash via Python..." -ForegroundColor Yellow

# Use Python to generate the hash
$Hash = python -c "from argon2 import PasswordHasher; print(PasswordHasher().hash('$PlainPassword'))"

if (-not $Hash) {
    Write-Host "❌ Failed to generate hash. Did you run 'pip install argon2-cffi'?" -ForegroundColor Red
    exit 1
}

Write-Host "Inserting admin user into database..." -ForegroundColor Yellow

$Sql = @"
INSERT INTO users (email, password_hash, is_admin, is_verified) 
VALUES ('$Email', '$Hash', true, true)
ON CONFLICT (email) 
DO UPDATE SET is_admin = true, is_verified = true;
"@

psql -h $DbHost -U $DbUser -d $DbName -c $Sql

if ($LASTEXITCODE -eq 0) {
    Write-Host "`n✅ Success! Admin account created:" -ForegroundColor Green
    Write-Host "   Email: $Email" -ForegroundColor Green
    Write-Host "   You can now log in at http://localhost:3000/login" -ForegroundColor Green
} else {
    Write-Host "`n❌ Database insert failed. Check your DB credentials." -ForegroundColor Red
}