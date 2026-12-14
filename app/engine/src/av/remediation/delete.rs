use std::fs::OpenOptions;
use std::io::{Seek, SeekFrom, Write};
use std::path::Path;
use tracing::{info, error};
use rand::{Rng, RngCore};

pub fn secure_delete(path: &Path) -> Result<(), String> {
    info!("Securely deleting file: {:?}", path);

    let mut file = match OpenOptions::new().write(true).open(path) {
        Ok(f) => f,
        Err(e) => return Err(format!("Failed to open file for deletion: {}", e)),
    };

    let metadata = file.metadata().map_err(|e| e.to_string())?;
    let size = metadata.len();

    let mut rng = rand::thread_rng();
    let mut buffer = vec![0u8; 4096];

    for pass in 1..=3 {
        file.seek(SeekFrom::Start(0)).map_err(|e| e.to_string())?;
        let mut bytes_written = 0;

        while bytes_written < size {
            let chunk_size = std::cmp::min(4096, (size - bytes_written) as usize);
            rng.fill_bytes(&mut buffer[..chunk_size]);
            
            if let Err(e) = file.write_all(&buffer[..chunk_size]) {
                error!("Failed to overwrite during pass {}: {}", pass, e);
                return Err(format!("Overwrite failed: {}", e));
            }
            bytes_written += chunk_size as u64;
        }
        file.flush().map_err(|e| e.to_string())?;
    }

    let random_name: String = rand::thread_rng()
        .sample_iter(&rand::distributions::Alphanumeric)
        .take(16)
        .map(char::from)
        .collect();
    
    let temp_path = path.with_file_name(random_name);
    let _ = std::fs::rename(path, &temp_path);

    match std::fs::remove_file(&temp_path) {
        Ok(_) => {
            info!("File securely deleted: {:?}", path);
            Ok(())
        }
        Err(e) => Err(format!("Failed to delete file: {}", e)),
    }
}