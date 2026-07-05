use anyhow::{anyhow, Result};
use self_update::backends::github;
use self_update::update::ReleaseUpdate;
use std::env;

const REPO_OWNER: &str = "JoseVteRS";
const REPO_NAME: &str = "silencio-ai";
const BIN_NAME: &str = "silencio-ai";

pub fn run_update(dry_run: bool, force: bool) -> Result<()> {
    let target = self_update::get_target();
    let current = self_update::cargo_crate_version!();

    println!("Comprobando actualizaciones para {BIN_NAME} {current} ({target})...");

    let updater = build_updater(force, target)?;

    if dry_run {
        return check_only(updater.as_ref(), current, target);
    }

    if force {
        println!("Reinstalando la ultima release disponible (--force)...");
    }

    let status = updater
        .update()
        .map_err(|err| hint_runtime_error(err, target))?;

    if status.updated() {
        println!("Actualizado a {} correctamente.", status.version());
        println!("Ejecutable: {}", exe_display_path());
    } else {
        println!("Ya estas en la ultima version ({}).", status.version());
    }

    Ok(())
}

fn check_only(updater: &dyn ReleaseUpdate, current: &str, target: &str) -> Result<()> {
    let release = updater
        .get_latest_release()
        .map_err(|err| hint_runtime_error(err, target))?;

    println!("Version actual:   {current}");
    println!("Ultima release:   {}", release.version);
    println!("Tag:              {}", release.name);
    println!("Plataforma:       {target}");

    if release.version == current {
        println!("Estado: ya estas al dia (dry-run, sin descarga).");
    } else {
        println!("Estado: hay una actualizacion disponible (dry-run, sin descarga).");
        println!("Ejecuta `silencio-ai update` para instalarla.");
    }

    Ok(())
}

fn build_updater(force: bool, target: &str) -> Result<Box<dyn ReleaseUpdate>> {
    let current = if force {
        "0.0.0"
    } else {
        self_update::cargo_crate_version!()
    };

    let mut builder = github::Update::configure();
    builder
        .repo_owner(REPO_OWNER)
        .repo_name(REPO_NAME)
        .bin_name(BIN_NAME)
        .target(target)
        .current_version(current)
        .show_download_progress(true)
        .no_confirm(true);

    builder
        .build()
        .map_err(|err| hint_config_error(err, target))
}

fn exe_display_path() -> String {
    env::current_exe()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| "desconocida".into())
}

fn hint_config_error(err: self_update::errors::Error, target: &str) -> anyhow::Error {
    let message = err.to_string();
    let mut hints = vec![
        format!("plataforma (target): {target}"),
        format!("repositorio: {REPO_OWNER}/{REPO_NAME}"),
    ];
    hints.extend(config_hints(&message, target));
    anyhow!("{message}\n  - {}", hints.join("\n  - "))
}

fn hint_runtime_error(err: self_update::errors::Error, target: &str) -> anyhow::Error {
    let message = err.to_string();
    let mut hints = vec![
        format!("plataforma (target): {target}"),
        format!("repositorio: {REPO_OWNER}/{REPO_NAME}"),
        format!("ejecutable: {}", exe_display_path()),
    ];
    hints.extend(runtime_hints(&message, target));
    anyhow!("{message}\n  - {}", hints.join("\n  - "))
}

fn config_hints(message: &str, target: &str) -> Vec<String> {
    let lower = message.to_lowercase();
    let mut hints = Vec::new();

    if lower.contains("404") || lower.contains("not found") {
        hints.push(
            "el repositorio aun no tiene releases publicadas; espera a que CI publique un tag v*"
                .into(),
        );
    }
    if lower.contains("asset") || lower.contains("target") {
        hints.push(format!(
            "no hay binario publicado para `{target}`; revisa los assets del release en GitHub"
        ));
    }

    hints
}

fn runtime_hints(message: &str, target: &str) -> Vec<String> {
    let lower = message.to_lowercase();
    let mut hints = Vec::new();

    if lower.contains("404") || lower.contains("not found") {
        hints.push(
            "no se encontro release en GitHub; publica un tag v* con el workflow de release".into(),
        );
    }
    if lower.contains("asset") || lower.contains("no matching") {
        hints.push(format!(
            "ningun asset coincide con `{target}`; el nombre del archivo debe incluir el triple"
        ));
    }
    if lower.contains("permission") || lower.contains("denied") || lower.contains("access") {
        hints.push(
            "permiso denegado al reemplazar el binario; prueba con sudo o reinstala con cargo install --force"
                .into(),
        );
        hints.push(format!("ruta del binario: {}", exe_display_path()));
    }
    if lower.contains("network")
        || lower.contains("connection")
        || lower.contains("timeout")
        || lower.contains("dns")
    {
        hints.push("error de red; comprueba conectividad y acceso a api.github.com".into());
    }
    if lower.contains("ssl") || lower.contains("tls") {
        hints.push("error TLS; comprueba fecha del sistema y certificados".into());
    }

    hints.push(
        "prueba `silencio-ai --dry-run update` para ver la version remota sin descargar".into(),
    );
    hints
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_hints_include_target_on_asset_error() {
        let hints = runtime_hints("no matching asset for target", "x86_64-unknown-linux-gnu");
        assert!(hints.iter().any(|h| h.contains("x86_64-unknown-linux-gnu")));
    }

    #[test]
    fn config_hints_mention_missing_releases() {
        let hints = config_hints("404 Not Found", "aarch64-unknown-linux-gnu");
        assert!(hints.iter().any(|h| h.contains("releases")));
    }
}
