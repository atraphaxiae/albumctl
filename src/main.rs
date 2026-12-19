// SPDX-FileCopyrightText: Copyright (C) Nile Jocson <atraphaxiae@gmail.com>
// SPDX-License-Identifier: MPL-2.0

use clap::Parser;

use crate::cli::Cli;

mod cli;
mod module;
mod result;
mod replaygain;
mod source;
mod transcode;

fn main() {
	let args = Cli::parse();
}
