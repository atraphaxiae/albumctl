// SPDX-FileCopyrightText: Copyright (C) Nile Jocson <atraphaxiae@gmail.com>
// SPDX-License-Identifier: MPL-2.0

use std::process::ExitCode;

use clap::Parser;
use error_stack::ResultExt;
use thiserror::Error;

use crate::{
	cli::{Cli, Command},
	command::{build, check},
	result::Result,
};

mod cli;
mod command;
mod index;
mod manifest;
mod module;
mod prepare;
mod result;
mod unit;

fn main() -> ExitCode {
	match run() {
		Ok(()) => ExitCode::SUCCESS,
		Err(e) => {
			eprintln!("{e:?}");
			ExitCode::FAILURE
		}
	}
}

fn run() -> Result<(), RunError> {
	let args = Cli::parse();
	match args.command {
		Command::Build {
			source_dir,
			output_dir,
			preset_name,
		} => build(source_dir, output_dir, preset_name).change_context(RunError)?,

		Command::Check {
			source_dir,
			output_dir,
			preset_name,
		} => check(source_dir, output_dir, preset_name).change_context(RunError)?,
	}

	Ok(())
}

#[derive(Debug, Error)]
#[error("albumctl encountered a fatal error")]
struct RunError;
