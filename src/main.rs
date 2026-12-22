// SPDX-FileCopyrightText: Copyright (C) Nile Jocson <atraphaxiae@gmail.com>
// SPDX-License-Identifier: MPL-2.0

use std::process::ExitCode;

use crate::run::run;

mod build;
mod cli;
mod load;
mod manifest;
mod module;
mod replaygain;
mod result;
mod run;
mod source;
mod transcode;

fn main() -> ExitCode {
	match run() {
		Ok(()) => ExitCode::SUCCESS,
		Err(e) => {
			eprintln!("{e:?}\n");
			ExitCode::FAILURE
		}
	}
}
