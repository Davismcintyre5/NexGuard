use std::process::Command;
use tracing::info;
use crate::firewall::FirewallRule;

pub fn apply_rules(rules: &[FirewallRule]) -> Result<(), String> {
    info!("Applying Windows Firewall rules via netsh...");

    let mut script = elevation_probe_lines();
    script.extend(reset_rule_lines());

    for rule in rules {
        let direction = if rule.direction == "inbound" { "in" } else { "out" };
        let action = if rule.action == "allow" { "allow" } else { "block" };
        let mut command = format!(
            "netsh advfirewall firewall add rule name=NexGuardRule_{} dir={} action={} protocol={}",
            rule.id,
            direction,
            action,
            rule.protocol.to_uppercase()
        );

        if let Some(port) = rule.port {
            if rule.direction == "inbound" {
                command.push_str(&format!(" localport={}", port));
            } else {
                command.push_str(&format!(" remoteport={}", port));
            }
        }

        if let Some(ip) = &rule.remote_ip {
            command.push_str(&format!(" remoteip={}", ip));
        }

        if let Some(app) = &rule.app_name {
            command.push_str(&format!(" program={}", app));
        }

        script.push(command);
        script.push("if errorlevel 1 exit /b 1".into());
    }

    script.push("exit /b 0".into());
    run_script(&script)
}

pub fn reset_rules() -> Result<(), String> {
    info!("Resetting Windows Firewall NexGuard rules...");
    let mut script = elevation_probe_lines();
    script.extend(reset_rule_lines());
    script.push("exit /b 0".into());
    run_script(&script)
}

fn elevation_probe_lines() -> Vec<String> {
    vec![
        "@echo off".into(),
        "netsh advfirewall firewall add rule name=NexGuardElevationProbe dir=in action=block protocol=ANY".into(),
        "if errorlevel 1 exit /b 1".into(),
        "netsh advfirewall firewall delete rule name=NexGuardElevationProbe".into(),
        "if errorlevel 1 exit /b 1".into(),
    ]
}

fn reset_rule_lines() -> Vec<String> {
    let mut lines = Vec::new();

    for i in 0..64 {
        lines.push(format!(
            "netsh advfirewall firewall delete rule name=NexGuardRule_{}",
            i
        ));
    }

    for id in [
        "home_in_block",
        "home_out_allow",
        "home_local_allow",
        "pub_in_block",
        "pub_out_dns",
        "pub_out_https",
        "pub_out_http",
        "pub_out_block",
        "custom_in_block",
        "custom_out_allow",
    ] {
        lines.push(format!(
            "netsh advfirewall firewall delete rule name=NexGuardRule_{}",
            id
        ));
    }

    lines
}

fn run_script(lines: &[String]) -> Result<(), String> {
    let temp_dir = std::env::temp_dir();
    let script_path = temp_dir.join(format!(
        "nexguard-firewall-{}-{}.cmd",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_millis()
    ));
    let wrapper_path = temp_dir.join(format!(
        "nexguard-firewall-wrapper-{}-{}.cmd",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_millis()
    ));
    let log_path = temp_dir.join(format!(
        "nexguard-firewall-{}-{}.log",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_millis()
    ));

    std::fs::write(&script_path, lines.join("\r\n"))
        .map_err(|e| format!("Failed to create firewall script: {}", e))?;
    std::fs::write(
        &wrapper_path,
        format!(
            "@echo off\r\ncall \"{}\" > \"{}\" 2>&1\r\nexit /b %errorlevel%",
            script_path.to_string_lossy(),
            log_path.to_string_lossy()
        ),
    )
    .map_err(|e| format!("Failed to create elevated firewall wrapper: {}", e))?;

    let direct = Command::new("cmd.exe")
        .args(["/d", "/c", &script_path.to_string_lossy()])
        .output();

    let direct_result = match direct {
        Ok(output) if output.status.success() => {
            let _ = std::fs::remove_file(&script_path);
            let _ = std::fs::remove_file(&wrapper_path);
            let _ = std::fs::remove_file(&log_path);
            info!("NexGuard firewall rules applied.");
            return Ok(());
        }
        Ok(output) => Some(format_output(&output.stdout, &output.stderr)),
        Err(e) => Some(e.to_string()),
    };

    let escaped_wrapper = wrapper_path.to_string_lossy().replace('\'', "''");
    let elevated_command = format!(
        "& {{ $p = Start-Process -Verb RunAs -Wait -PassThru -FilePath 'cmd.exe' -ArgumentList '/d','/c','{}'; exit $p.ExitCode }}",
        escaped_wrapper
    );

    let elevated = Command::new("powershell.exe")
        .args(["-NoProfile", "-Command", &elevated_command])
        .output();

    let elevated_output = std::fs::read_to_string(&log_path).unwrap_or_default();
    let _ = std::fs::remove_file(&script_path);
    let _ = std::fs::remove_file(&wrapper_path);
    let _ = std::fs::remove_file(&log_path);

    match elevated {
        Ok(output) if output.status.success() => {
            info!("NexGuard firewall rules applied with elevation.");
            Ok(())
        }
        Ok(output) => Err(format!(
            "Firewall elevation failed. Direct error: {}. Elevated error: {}. Script output: {}",
            direct_result.unwrap_or_default(),
            format_output(&output.stdout, &output.stderr),
            elevated_output.trim()
        )),
        Err(e) => Err(format!(
            "Failed to launch elevated firewall command: {}. Direct error: {}",
            e,
            direct_result.unwrap_or_default()
        )),
    }
}

fn format_output(stdout: &[u8], stderr: &[u8]) -> String {
    let stdout = String::from_utf8_lossy(stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(stderr).trim().to_string();

    match (stdout.is_empty(), stderr.is_empty()) {
        (true, true) => "No output".into(),
        (false, true) => stdout,
        (true, false) => stderr,
        (false, false) => format!("{}\n{}", stdout, stderr),
    }
}