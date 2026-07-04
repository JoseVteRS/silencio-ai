use crate::error::Result;
use crate::types::{AgentKind, DetectionResult};
use camino::Utf8PathBuf;

pub fn detect_dir(agent: AgentKind, config_dir: Utf8PathBuf) -> Result<DetectionResult> {
    let detected = config_dir.is_dir();
    let details = if detected {
        vec![format!("config dir found at {config_dir}")]
    } else {
        vec![format!("config dir missing at {config_dir}")]
    };
    Ok(DetectionResult {
        agent,
        detected,
        config_dir: detected.then_some(config_dir),
        details,
    })
}
