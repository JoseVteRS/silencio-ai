mod update;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use silencio_ai_core::{
    adapter_for, detect_all, execute_operations, init_project, load_backup_index,
    load_project_state, record_install, refresh_registry, run_doctor, save_project_state,
    AgentKind, ComponentKind, DoctorSeverity, Environment, ExecuteOptions, InstallRequest,
    InstallTarget, Preset, SilencioError,
};
use std::process::ExitCode;
use tracing_subscriber::EnvFilter;

#[derive(Parser)]
#[command(
    name = "silencio-ai",
    version,
    about = "AI agent ecosystem configurator"
)]
struct Cli {
    #[arg(long, global = true)]
    dry_run: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Init,
    Detect,
    Install {
        #[arg(long)]
        agent: String,
        #[arg(long, default_value = "developer")]
        preset: String,
        #[arg(long, value_delimiter = ',')]
        component: Vec<String>,
        #[arg(long)]
        allow_unmanaged_overwrite: bool,
    },
    Sync {
        #[arg(long)]
        agent: Option<String>,
    },
    Registry {
        #[command(subcommand)]
        command: RegistryCommands,
    },
    Backup {
        #[command(subcommand)]
        command: BackupCommands,
    },
    Doctor,
    /// Actualiza silencio-ai a la ultima version desde GitHub Releases
    Update {
        /// Fuerza la reinstalacion aunque ya estes al dia
        #[arg(long)]
        force: bool,
    },
    Tui,
}

#[derive(Subcommand)]
enum RegistryCommands {
    Refresh,
    Inspect,
}

#[derive(Subcommand)]
enum BackupCommands {
    List,
    Restore {
        #[arg(long)]
        backup: String,
        #[arg(long)]
        target: String,
    },
}

fn main() -> ExitCode {
    if let Err(err) = run() {
        eprintln!("error: {err:#}");
        ExitCode::from(
            if matches!(
                err.downcast_ref::<SilencioError>(),
                Some(SilencioError::DoctorFailed)
            ) {
                2
            } else {
                1
            },
        )
    } else {
        ExitCode::SUCCESS
    }
}

fn run() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .try_init()
        .ok();

    let cli = Cli::parse();
    let env = Environment::detect().context("detect environment")?;

    match cli.command {
        Commands::Init => cmd_init(&env, cli.dry_run)?,
        Commands::Detect => cmd_detect(&env)?,
        Commands::Install {
            agent,
            preset,
            component,
            allow_unmanaged_overwrite,
        } => cmd_install(
            &env,
            &agent,
            &preset,
            &component,
            cli.dry_run,
            allow_unmanaged_overwrite,
        )?,
        Commands::Sync { agent } => cmd_sync(&env, agent.as_deref(), cli.dry_run)?,
        Commands::Registry { command } => match command {
            RegistryCommands::Refresh => cmd_registry_refresh(&env, cli.dry_run)?,
            RegistryCommands::Inspect => cmd_registry_inspect(&env)?,
        },
        Commands::Backup { command } => match command {
            BackupCommands::List => cmd_backup_list(&env)?,
            BackupCommands::Restore { backup, target } => {
                cmd_backup_restore(&env, &backup, &target, cli.dry_run)?
            }
        },
        Commands::Doctor => cmd_doctor(&env)?,
        Commands::Update { force } => update::run_update(cli.dry_run, force)?,
        Commands::Tui => silencio_ai_tui::run(&env).context("run tui")?,
    }

    Ok(())
}

fn cmd_init(env: &Environment, dry_run: bool) -> Result<()> {
    let ops = init_project(env)?;
    let mut state = load_project_state(env)?;
    let report = execute_operations(
        env,
        &ops,
        &mut state,
        ExecuteOptions {
            dry_run,
            ..Default::default()
        },
    )?;
    print_report("init", &report);
    Ok(())
}

fn cmd_detect(env: &Environment) -> Result<()> {
    let results = detect_all(env)?;
    for result in results {
        let status = if result.detected { "found" } else { "missing" };
        println!("{}: {status}", result.agent);
        for detail in result.details {
            println!("  - {detail}");
        }
    }
    Ok(())
}

fn cmd_install(
    env: &Environment,
    agent: &str,
    preset: &str,
    components: &[String],
    dry_run: bool,
    allow_unmanaged_overwrite: bool,
) -> Result<()> {
    let agent: AgentKind = agent.parse().map_err(|e: String| anyhow::anyhow!(e))?;
    let preset: Preset = preset.parse().map_err(|e: String| anyhow::anyhow!(e))?;
    let component_kinds = resolve_components(preset, components)?;

    let adapter = adapter_for(agent)?;
    let request = InstallRequest {
        target: InstallTarget {
            agent,
            project_root: env.cwd.clone(),
        },
        preset,
        components: component_kinds,
        dry_run,
        allow_unmanaged_overwrite,
    };
    let plan = adapter.plan_install(env, &request)?;
    let mut state = load_project_state(env)?;
    let report = execute_operations(
        env,
        &plan.operations,
        &mut state,
        ExecuteOptions {
            dry_run,
            allow_unmanaged_overwrite,
        },
    )?;
    if !dry_run {
        let fingerprint = state.registry_fingerprint.clone();
        record_install(&mut state, &plan, &request, fingerprint);
        save_project_state(env, &state)?;
    }
    print_report("install", &report);
    Ok(())
}

fn cmd_sync(env: &Environment, agent: Option<&str>, dry_run: bool) -> Result<()> {
    let agents: Vec<AgentKind> = if let Some(agent) = agent {
        vec![agent.parse().map_err(|e: String| anyhow::anyhow!(e))?]
    } else {
        AgentKind::all().to_vec()
    };

    for agent in agents {
        cmd_install(env, &agent.to_string(), "minimal", &[], dry_run, false)?;
    }
    Ok(())
}

fn cmd_registry_refresh(env: &Environment, dry_run: bool) -> Result<()> {
    let mut state = load_project_state(env)?;
    let report = refresh_registry(env, &mut state, dry_run)?;
    print_report("registry refresh", &report);
    Ok(())
}

fn cmd_registry_inspect(env: &Environment) -> Result<()> {
    let md = env.registry_dir().join("skill-registry.md");
    let json = env.registry_dir().join("skill-registry.json");
    if md.exists() {
        println!("markdown: {md}");
    }
    if json.exists() {
        println!("json: {json}");
    }
    if !md.exists() && !json.exists() {
        println!("registry not found; run `silencio-ai registry refresh`");
    }
    Ok(())
}

fn cmd_backup_list(env: &Environment) -> Result<()> {
    let index = load_backup_index(env)?;
    if index.entries.is_empty() {
        println!("no backups");
        return Ok(());
    }
    for entry in index.entries {
        println!("{} -> {}", entry.original, entry.backup);
    }
    Ok(())
}

fn cmd_backup_restore(env: &Environment, backup: &str, target: &str, dry_run: bool) -> Result<()> {
    if dry_run {
        println!("would restore {backup} -> {target}");
        return Ok(());
    }
    std::fs::copy(backup, target).with_context(|| format!("restore {backup} -> {target}"))?;
    println!("restored {backup} -> {target}");
    let _ = env;
    Ok(())
}

fn cmd_doctor(env: &Environment) -> Result<()> {
    let report = run_doctor(env)?;
    for issue in &report.issues {
        let label = match issue.severity {
            DoctorSeverity::Error => "error",
            DoctorSeverity::Warning => "warn",
            DoctorSeverity::Info => "info",
        };
        if let Some(path) = &issue.path {
            println!("{label}: {} ({path})", issue.message);
        } else {
            println!("{label}: {}", issue.message);
        }
    }
    if report.has_errors() {
        return Err(SilencioError::DoctorFailed.into());
    }
    Ok(())
}

fn resolve_components(preset: Preset, explicit: &[String]) -> Result<Vec<ComponentKind>> {
    if preset == Preset::Custom {
        if explicit.is_empty() {
            anyhow::bail!("custom preset requires --component");
        }
        explicit
            .iter()
            .map(|c| c.parse().map_err(|e: String| anyhow::anyhow!(e)))
            .collect()
    } else if explicit.is_empty() {
        Ok(preset.components())
    } else {
        explicit
            .iter()
            .map(|c| c.parse().map_err(|e: String| anyhow::anyhow!(e)))
            .collect()
    }
}

fn print_report(label: &str, report: &silencio_ai_core::ExecutionReport) {
    let mode = if report.dry_run { "dry-run" } else { "applied" };
    println!("{label} ({mode}): {} operation(s)", report.applied.len());
    for path in &report.applied {
        println!("  + {path}");
    }
    for path in &report.skipped {
        println!("  ! skipped {path}");
    }
    for path in &report.backed_up {
        println!("  ~ backup {path}");
    }
}
