use tracing::{info, warn};
use std::fs::File;
use std::io::Read;

pub async fn run() -> u64 {
    info!("Starting Boot Sector Scan...");
    let mut threats = 0;

    #[cfg(target_os = "windows")]
    {
        if let Ok(mut file) = File::open(r"\\.\PhysicalDrive0") {
            let mut mbr = [0u8; 512];
            if let Ok(_) = file.read_exact(&mut mbr) {
                if !is_valid_mbr(&mbr) {
                    warn!("Boot sector anomaly detected!");
                    threats += 1;
                }
            }
        }
    }

    #[cfg(target_os = "linux")]
    {
        if let Ok(mut file) = File::open("/dev/sda") {
            let mut mbr = [0u8; 512];
            if let Ok(_) = file.read_exact(&mut mbr) {
                if !is_valid_mbr(&mbr) {
                    warn!("Boot sector anomaly detected!");
                    threats += 1;
                }
            }
        }
    }

    info!("Boot Scan complete. Found {} threats.", threats);
    threats
}

fn is_valid_mbr(mbr: &[u8]) -> bool {
    mbr[510] == 0x55 && mbr[511] == 0xAA
}