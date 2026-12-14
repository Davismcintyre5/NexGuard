use std::path::Path;
use tracing::{info, warn};

pub fn repair_file(path: &Path) -> Result<(), String> {
    info!("Attempting to repair file: {:?}", path);

    let mut data = std::fs::read(path).map_err(|e| e.to_string())?;
    let mut modified = false;

    // Example: If it's an HTML file, strip <script> tags
    if let Some(ext) = path.extension() {
        if ext == "html" || ext == "htm" {
            let text = String::from_utf8_lossy(&data).to_string();
            let cleaned = text.replace("<script>", "<!-- <script>").replace("</script>", "</script> -->");
            if cleaned != text {
                data = cleaned.into_bytes();
                modified = true;
            }
        }
    }

    if modified {
        std::fs::write(path, data).map_err(|e| e.to_string())?;
        info!("Successfully repaired file: {:?}", path);
        Ok(())
    } else {
        warn!("Could not repair file, no known patterns found to clean.");
        Err("Repair failed: Unknown infection".into())
    }
}