use crate::{
    error::{DgetError::ServiceCommandError, ServiceCommandErrorKind},
    service::Service,
    traits::CliCommand,
};

pub struct ServiceCommand {}

impl CliCommand for ServiceCommand {
    const NAME: &str = "service";
    const ALIAS: &str = "s";

    fn build_command() -> clap::Command {
        clap::Command::new(Self::NAME)
            .alias(Self::ALIAS)
            .about("")
            .arg_required_else_help(true)
            .subcommand_required(true)
            .subcommand(ServiceRunSubCommand::build_command())
    }

    fn parse_command(matches: &clap::ArgMatches) -> Result<(), crate::error::DgetError> {
        match matches.subcommand() {
            Some((ServiceRunSubCommand::NAME, matches)) => {
                ServiceRunSubCommand::parse_command(matches)
            }
            _ => {
                return Err(ServiceCommandError(
                    ServiceCommandErrorKind::UnknownSubCommand,
                ));
            }
        }
    }
}

struct ServiceRunSubCommand {}
impl CliCommand for ServiceRunSubCommand {
    const NAME: &str = "run";

    const ALIAS: &str = "r";

    fn build_command() -> clap::Command {
        clap::Command::new(Self::NAME).alias(Self::ALIAS).about("")
    }

    fn parse_command(_: &clap::ArgMatches) -> Result<(), crate::error::DgetError> {
        Service::run()
    }
}

/* TODO: service-manager
struct ServiceInstallSubCommand {}
struct ServiceUninstallSubCommand {}
struct ServiceStartSubCommand {}
struct ServiceStopSubCommand {}
*/
