use clap::Command;
use serde::Serialize;

const SCHEMA_VERSION: &str = "1";

#[derive(Debug, Serialize)]
pub struct AgentContext {
    schema_version: &'static str,
    cli: CliSummary,
    source_findings: Vec<SourceFinding>,
    conventions: AgentConventions,
    commands: Vec<CommandContext>,
}

#[derive(Debug, Serialize)]
struct CliSummary {
    name: String,
    about: Option<String>,
    global_flags: Vec<FlagContext>,
}

#[derive(Debug, Serialize)]
struct SourceFinding {
    title: &'static str,
    url: &'static str,
    applied_as: &'static str,
}

#[derive(Debug, Serialize)]
struct AgentConventions {
    structured_context_command: &'static str,
    json_flag: &'static str,
    bounded_list_default: &'static str,
    diagnostics_stream: &'static str,
    mutation_boundary: &'static str,
    vocabulary_policy: VocabularyPolicy,
    current_coverage_notes: Vec<&'static str>,
}

#[derive(Debug, Serialize)]
struct VocabularyPolicy {
    canonical_verbs: Vec<&'static str>,
    banned_command_names: Vec<&'static str>,
    banned_flags: Vec<&'static str>,
    confirmation_bypass_flag: &'static str,
}

#[derive(Debug, Serialize)]
struct CommandContext {
    name: String,
    about: Option<String>,
    flags: Vec<FlagContext>,
    subcommands: Vec<CommandContext>,
}

#[derive(Debug, Serialize)]
struct FlagContext {
    name: String,
    takes_value: bool,
    help: Option<String>,
    default_values: Vec<String>,
}

pub fn run(root: Command) -> anyhow::Result<()> {
    let context = build_agent_context(root);
    println!("{}", serde_json::to_string_pretty(&context)?);
    Ok(())
}

fn build_agent_context(mut root: Command) -> AgentContext {
    root.build();
    let cli = CliSummary {
        name: root.get_name().to_string(),
        about: root.get_about().map(ToString::to_string),
        global_flags: flags_for(&root),
    };
    let commands = root.get_subcommands().map(command_context).collect();

    AgentContext {
        schema_version: SCHEMA_VERSION,
        cli,
        source_findings: source_findings(),
        conventions: conventions(),
        commands,
    }
}

fn source_findings() -> Vec<SourceFinding> {
    vec![
        SourceFinding {
            title: "10 Principles for Agent-Native CLIs",
            url: "https://x.com/trevin/status/2051316002730991795",
            applied_as: "versioned agent-context, local feedback, vocabulary guardrails",
        },
        SourceFinding {
            title: "Cloudflare CLI local explorer",
            url: "https://blog.cloudflare.com/cf-cli-local-explorer/",
            applied_as:
                "single structured introspection surface and mechanically tested vocabulary policy",
        },
        SourceFinding {
            title: "HeyGen CLI",
            url: "https://github.com/heygen-com/heygen-cli",
            applied_as: "structured stdout expectation, --wait follow-up backlog, and self-describing command expectations",
        },
        SourceFinding {
            title: "HeyGen skills",
            url: "https://github.com/heygen-com/skills",
            applied_as: "agent friction feedback lane and structured refusal expectations",
        },
    ]
}

fn conventions() -> AgentConventions {
    AgentConventions {
        structured_context_command: "vel agent-context",
        json_flag: "--json",
        bounded_list_default: "list commands should default to a bounded result set and expose --limit where applicable",
        diagnostics_stream: "data goes to stdout; diagnostics and failures go to stderr",
        mutation_boundary: "mutations remain backend-mediated; destructive or writeback paths require explicit operator-safe commands",
        vocabulary_policy: VocabularyPolicy {
            canonical_verbs: vec![
                "list", "get", "create", "update", "delete", "show", "inspect", "run",
            ],
            banned_command_names: vec!["info", "ls"],
            banned_flags: vec![
                "--skip-confirmations",
                "--format-json",
                "--output-json",
                "--output",
            ],
            confirmation_bypass_flag: "--force",
        },
        current_coverage_notes: vec![
            "Vel currently uses --json for structured output; remaining JSON coverage gaps should be closed command by command.",
            "Run and connect lifecycle commands are the current durable async ledger; new async submission commands should add --wait or map onto those lifecycle surfaces.",
            "Feedback is local by default and only posts upstream when explicitly configured.",
        ],
    }
}

fn command_context(command: &Command) -> CommandContext {
    CommandContext {
        name: command.get_name().to_string(),
        about: command.get_about().map(ToString::to_string),
        flags: flags_for(command),
        subcommands: command.get_subcommands().map(command_context).collect(),
    }
}

fn flags_for(command: &Command) -> Vec<FlagContext> {
    command
        .get_arguments()
        .filter_map(|arg| {
            let long = arg.get_long()?;
            Some(FlagContext {
                name: format!("--{long}"),
                takes_value: arg.get_action().takes_values(),
                help: arg.get_help().map(ToString::to_string),
                default_values: arg
                    .get_default_values()
                    .iter()
                    .map(|value| value.to_string_lossy().to_string())
                    .collect(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::build_agent_context;
    use crate::Cli;
    use clap::CommandFactory;

    #[test]
    fn agent_context_includes_live_command_tree_and_conventions() {
        let context = build_agent_context(Cli::command());

        assert_eq!(context.schema_version, "1");
        assert!(context
            .commands
            .iter()
            .any(|command| command.name == "health"));
        assert!(context
            .commands
            .iter()
            .any(|command| command.name == "agent-context"));
        assert_eq!(context.conventions.json_flag, "--json");
        assert!(context
            .conventions
            .vocabulary_policy
            .banned_command_names
            .contains(&"info"));
    }
}
