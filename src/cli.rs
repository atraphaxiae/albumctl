// SPDX-FileCopyrightText: Copyright (C) Nile Jocson <atraphaxiae@gmail.com>
// SPDX-License-Identifier: MPL-2.0

use std::path::PathBuf;

use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(version, about)]
pub struct Cli {
	#[command(subcommand)]
	pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
	Build {
		source_dir: PathBuf,

		#[arg(short, long)]
		preset: String,

		#[arg(short, long)]
		output_dir: PathBuf,

		#[arg(short = 'n', long)]
		dry_run: bool,
	},
}
