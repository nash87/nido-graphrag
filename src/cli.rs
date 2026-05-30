// SPDX-License-Identifier: Apache-2.0

//! CLI integration for `nido graphrag`.

use clap::{Args, Subcommand};

#[derive(Debug, Args)]
pub struct GraphRagArgs {
    #[command(subcommand)]
    pub command: GraphRagCommand,
}

#[derive(Debug, Subcommand)]
pub enum GraphRagCommand {
    /// List the public backend profiles Nido knows how to target.
    Backends {
        /// Emit JSON instead of tab-separated text.
        #[arg(long)]
        json: bool,
    },
    /// List and validate registered knowledge/research inputs.
    Inputs {
        #[command(subcommand)]
        command: InputsCommand,
    },
    /// Print the public Postgres/pgvector schema used by durable overlays.
    Schema,
}

#[derive(Debug, Subcommand)]
pub enum InputsCommand {
    /// List registered knowledge inputs and external tools.
    List {
        /// Emit JSON instead of tab-separated text.
        #[arg(long)]
        json: bool,
    },
    /// Audit registered inputs and fail when required handoff sources drift.
    Audit {
        /// Emit JSON instead of a human-readable summary.
        #[arg(long)]
        json: bool,
    },
}

pub fn run(args: GraphRagArgs) -> anyhow::Result<()> {
    match args.command {
        GraphRagCommand::Backends { json } => {
            let profiles = crate::backend::list_backend_profiles();
            if json {
                println!("{}", serde_json::to_string_pretty(profiles)?);
            } else {
                for profile in profiles {
                    println!(
                        "{}\t{}\t{}\t{}",
                        profile.name,
                        profile.kind,
                        profile.posture.as_str(),
                        profile.role
                    );
                }
            }
            Ok(())
        }
        GraphRagCommand::Inputs { command } => match command {
            InputsCommand::List { json } => {
                let report = crate::inputs::builtin_report()?;
                if json {
                    println!("{}", serde_json::to_string_pretty(&report)?);
                } else {
                    for input in &report.inputs {
                        println!(
                            "input\t{}\t{}\t{}\t{}",
                            input.id, input.kind, input.exists, input.path
                        );
                    }
                    for tool in &report.tools {
                        println!(
                            "tool\t{}\t{}\t{}\t{}",
                            tool.id, tool.kind, tool.available, tool.command
                        );
                    }
                }
                Ok(())
            }
            InputsCommand::Audit { json } => {
                let audit = crate::inputs::builtin_audit()?;
                if json {
                    println!("{}", serde_json::to_string_pretty(&audit)?);
                } else {
                    println!(
                        "ok={}\tinputs={}\ttools={}\terrors={}\twarnings={}",
                        audit.ok,
                        audit.inputs,
                        audit.tools,
                        audit.errors.len(),
                        audit.warnings.len()
                    );
                    for finding in &audit.errors {
                        println!(
                            "error\t{}\t{}\t{}",
                            finding.code,
                            finding.id.as_deref().unwrap_or("-"),
                            finding.message
                        );
                    }
                    for finding in &audit.warnings {
                        println!(
                            "warning\t{}\t{}\t{}",
                            finding.code,
                            finding.id.as_deref().unwrap_or("-"),
                            finding.message
                        );
                    }
                }
                if audit.ok {
                    Ok(())
                } else {
                    anyhow::bail!(
                        "knowledge input audit failed with {} error(s)",
                        audit.errors.len()
                    )
                }
            }
        },
        GraphRagCommand::Schema => {
            println!("{}", crate::schema::SCHEMA.trim());
            Ok(())
        }
    }
}
