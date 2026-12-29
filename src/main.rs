// SPDX-FileCopyrightText: Copyright (C) Nile Jocson <atraphaxiae@gmail.com>
// SPDX-License-Identifier: MPL-2.0

use std::process::ExitCode;

use clap::Parser;
use thiserror::Error;

use crate::{cli::Cli, result::Result};

mod cli;
mod result;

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

	Ok(())
}

#[derive(Debug, Error)]
#[error("albumctl encountered a fatal error")]
struct RunError;
