use axum::{http::StatusCode, response::IntoResponse, Json};
use serde_json::json;

pub async fn api_info() -> impl IntoResponse {
    (StatusCode::OK, Json(json!({
        "service": "NexGuard Web Application Firewall (WAF)",
        "version": "1.0.0",
        "description": "NexGuard is a real-time security middleware. Your external servers can forward incoming HTTP requests to our API to detect and block SQL Injection, XSS, and Path Traversal attempts before they hit your application.",
        "authentication": {
            "type": "API Key",
            "header": "x-api-key",
            "note": "Generate an API key from your NexGuard dashboard and pass it in the headers."
        },
        "endpoints": {
            "POST /v1/inspect": {
                "description": "Analyzes a payload for malicious patterns and returns a verdict.",
                "request_body": {
                    "ip_address": "string (required) - The incoming client IP",
                    "http_method": "string (required) - GET, POST, etc.",
                    "path": "string (required) - The requested URL path",
                    "payload": "string (required) - The request body or query string",
                    "user_agent": "string (optional) - The client User-Agent"
                },
                "example_request": {
                    "ip_address": "8.8.8.8",
                    "http_method": "POST",
                    "path": "/login",
                    "payload": "username=admin&password=123",
                    "user_agent": "Mozilla/5.0"
                },
                "response_body": {
                    "action": "string ('allow' or 'block')",
                    "reason": "string (nullable) - Reason for blocking",
                    "threat_type": "string (nullable) - e.g., 'SQL Injection', 'XSS'"
                }
            }
        },
        "integration_example": {
            "language": "JavaScript (Node.js)",
            "code": "const res = await fetch('https://api.nexguard.io/v1/inspect', {\n  method: 'POST',\n  headers: {\n    'Content-Type': 'application/json',\n    'x-api-key': process.env.NEXGUARD_API_KEY\n  },\n  body: JSON.stringify({\n    ip_address: req.ip,\n    http_method: req.method,\n    path: req.path,\n    payload: JSON.stringify(req.body),\n    user_agent: req.headers['user-agent']\n  })\n});\nconst verdict = await res.json();\nif (verdict.action === 'block') {\n  return res.status(403).send('Blocked by NexGuard: ' + verdict.reason);\n}"
        },
        "support": {
            "email": "support@nexguard.io",
            "documentation": "https://nexguard.io/docs"
        }
    })))
}