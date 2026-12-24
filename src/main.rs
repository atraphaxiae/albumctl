// SPDX-FileCopyrightText: Copyright (C) Nile Jocson <atraphaxiae@gmail.com>
// SPDX-License-Identifier: MPL-2.0

use std::process::ExitCode;

use error_stack::{Report, fmt::ColorMode};

use crate::run::run;

mod build;
mod cli;
mod incremental;
mod load;
mod manifest;
mod module;
mod replaygain;
mod result;
mod run;
mod source;
mod transcode;
mod unit;

fn main() -> ExitCode {
	Report::set_color_mode(ColorMode::Color);

	match run() {
		Ok(()) => ExitCode::SUCCESS,
		Err(e) => {
			eprintln!("{e:?}\n");
			ExitCode::FAILURE
		}
	}
}
