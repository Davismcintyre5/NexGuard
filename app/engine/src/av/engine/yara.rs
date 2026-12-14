use std::path::Path;

pub fn scan_with_yara(_path: &Path) -> bool {
    #[cfg(feature = "yara")]
    {
        return false;
    }
    
    #[cfg(not(feature = "yara"))]
    false
}