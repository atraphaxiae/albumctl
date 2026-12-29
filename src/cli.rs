// SPDX-FileCopyrightText: Copyright (C) Nile Jocson <atraphaxiae@gmail.com>
// SPDX-License-Identifier: MPL-2.0

use std::path::PathBuf;

use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
pub struct Cli {
	#[command(subcommand)]
	pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
	Build {
		source_dir: PathBuf,
		output_dir: PathBuf,
		preset_name: String,
	},

	Check {
		source_dir: PathBuf,
		output_dir: PathBuf,
		preset_name: String,
	},
}
