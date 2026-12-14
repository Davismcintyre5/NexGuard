use tracing::warn;
use crate::state::EngineState;

/// Validates the IPC token. 
/// The token is generated on first launch and stored in the OS Keychain.
/// Both the UI and Engine read it from the Keychain.
pub fn validate_token(state: &EngineState, token: &Option<String>) -> bool {
    let Some(provided_token) = token else {
        warn!("IPC request rejected: No token provided");
        return false;
    };

    let Some(expected_token) = &state.ipc_token else {
        warn!("IPC request rejected: Engine has no token configured");
        return false;
    };

    if provided_token != expected_token {
        warn!("IPC request rejected: Invalid token");
        return false;
    }

    true
}