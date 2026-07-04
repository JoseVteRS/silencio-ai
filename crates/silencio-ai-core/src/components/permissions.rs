use crate::agents::AgentAdapter;
use crate::assets::{template, AssetKey};
use crate::components::Component;
use crate::env::Environment;
use crate::error::Result;
use crate::types::{ComponentKind, FileOperation, InstallRequest};

pub struct PermissionsComponent;

impl Component for PermissionsComponent {
    fn kind(&self) -> ComponentKind {
        ComponentKind::Permissions
    }

    fn plan(
        &self,
        env: &Environment,
        adapter: &dyn AgentAdapter,
        _request: &InstallRequest,
    ) -> Result<Vec<FileOperation>> {
        let paths = adapter.config_paths(env);
        let dest = paths.config_dir.join("permissions.json");
        let content = template(AssetKey::Permissions).to_string();
        Ok(vec![FileOperation {
            path: dest,
            kind: crate::types::FileOperationKind::UpdateFile,
            destructive: true,
            backup_required: true,
            content: Some(content),
            reason: "install permissions".into(),
        }])
    }
}
