use std::path::Path;

pub fn is_suspicious(data: &[u8], path: &Path) -> bool {
    // Simple heuristic: Check if a script file has suspicious powershell commands
    if let Some(ext) = path.extension() {
        if ext == "ps1" || ext == "bat" || ext == "vbs" {
            let content = String::from_utf8_lossy(data);
            if content.contains("Invoke-WebRequest") && content.contains("IEX") {
                return true;
            }
        }
    }
    false
}