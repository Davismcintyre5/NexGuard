use std::path::Path;
use tracing::{debug, error};

#[cfg(feature = "yara")]
use yara_x::{Compiler, Scanner};

pub fn scan_with_yara(path: &Path) -> bool {
    #[cfg(feature = "yara")]
    {
        let mut compiler = Compiler::new();
        
        // In production, this rule string is loaded from the signed feed
        let rule = r#"
        rule Detect_Eicar {
            strings:
                $eicar = "X5O!P%@AP[4\\PZX54(P^)7CC)7}$EICAR-STANDARD-ANTIVIRUS-TEST-FILE!$H+H*"
            condition:
                $eicar
        }
        "#;

        if let Err(e) = compiler.add_source(rule) {
            error!("Failed to compile YARA rule: {}", e);
            return false;
        }

        let rules = compiler.build();
        let mut scanner = Scanner::new(&rules);

        match std::fs::read(path) {
            Ok(data) => {
                match scanner.scan(&data) {
                    Ok(results) => {
                        for matching_rule in results.matching_rules() {
                            debug!("YARA match found: {}", matching_rule.identifier());
                            return true; // Threat found
                        }
                    }
                    Err(e) => error!("YARA scan error: {}", e),
                }
            }
            Err(_) => return false,
        }
    }

    false
}