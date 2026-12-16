use clap::Subcommand;
use std::{collections::BTreeMap, io::Write, path::PathBuf};
#[derive(Subcommand)]
pub(super) enum AutomationCommand {
    Validate {
        #[arg(long)]
        workspace: PathBuf,
        #[arg(long)]
        config: PathBuf,
    },
    Status {
        #[arg(long)]
        workspace: PathBuf,
    },
    Serve {
        #[arg(long)]
        workspace: PathBuf,
        #[arg(long)]
        config: PathBuf,
    },
    RunNow {
        #[arg(long)]
        workspace: PathBuf,
        #[arg(long)]
        config: PathBuf,
        #[arg(long)]
        job: String,
    },
    Send {
        #[arg(long)]
        workspace: PathBuf,
        #[arg(long)]
        config: PathBuf,
        #[arg(long)]
        subject: String,
        #[arg(long)]
        body_file: PathBuf,
        #[arg(long)]
        attachment: Vec<PathBuf>,
    },
}

pub(super) fn automation_action(
    command: AutomationCommand,
    out: &mut impl Write,
) -> Result<bool, Box<dyn std::error::Error>> {
    use mgb_ops::app::{
        AutomationControl, AutomationState, automation_status, publish_automation_artifacts,
        read_automation_config, run_automation, run_automation_now, send_automation_email,
    };
    let control = AutomationControl::default();
    if matches!(
        command,
        AutomationCommand::Serve { .. } | AutomationCommand::RunNow { .. }
    ) {
        let signal = control.clone();
        ctrlc::set_handler(move || signal.stop())?;
    }
    let successful = match command {
        AutomationCommand::Validate { workspace, config } => {
            let config = read_automation_config(&workspace, &config)?;
            serde_json::to_writer(&mut *out, &BTreeMap::from([("jobs", config.jobs.len())]))?;
            true
        }
        AutomationCommand::Status { workspace } => {
            serde_json::to_writer(&mut *out, &automation_status(&workspace)?)?;
            true
        }
        AutomationCommand::Serve { workspace, config } => {
            let config = read_automation_config(&workspace, &config)?;
            writeln!(out, "Scheduler running")?;
            out.flush()?;
            run_automation(&workspace, &config, &control, publish_automation_artifacts)?;
            return Ok(true);
        }
        AutomationCommand::RunNow {
            workspace,
            config,
            job,
        } => {
            let config = read_automation_config(&workspace, &config)?;
            let status = run_automation_now(
                &workspace,
                &config,
                &job,
                &control,
                publish_automation_artifacts,
            )?;
            serde_json::to_writer(&mut *out, &status)?;
            status.state == AutomationState::Completed
        }
        AutomationCommand::Send {
            workspace,
            config,
            subject,
            body_file,
            attachment,
        } => {
            let config = read_automation_config(&workspace, &config)?;
            let smtp = config
                .smtp
                .as_ref()
                .ok_or("automation config requires [smtp]")?;
            let body = std::fs::read_to_string(workspace.join(body_file))?;
            send_automation_email(&workspace, smtp, &subject, &body, &attachment)?;
            writeln!(out, "Delivery accepted")?;
            return Ok(true);
        }
    };
    writeln!(out)?;
    Ok(successful)
}
