use crate::{
    CodedError, ErrorCode, Result,
    config::CodedConfig,
    types::{ModeDefinition, Modes},
};

pub fn list_modes(config: &CodedConfig) -> Result<Vec<ModeDefinition>> {
    let mut modes: Modes = serde_json::from_str(include_str!("../../../assets/modes.json"))
        .map_err(|e| CodedError::caused_by(ErrorCode::Config, "Invalid bundled modes.", e))?;
    for (id, mode) in config.modes.iter().flatten() {
        let mut mode = mode.clone();
        mode.id = id.clone();
        modes.insert(id.clone(), mode);
    }
    Ok(modes.into_values().collect())
}

pub fn get_mode(config: &CodedConfig, id: &str) -> Result<ModeDefinition> {
    let modes = list_modes(config)?;
    modes
        .iter()
        .find(|m| m.id == id)
        .or_else(|| modes.iter().find(|m| m.id == "build"))
        .cloned()
        .ok_or_else(|| CodedError::config("Build mode is unavailable."))
}
