// SPDX-FileCopyrightText: Copyright (C) Nile Jocson <atraphaxiae@gmail.com>
// SPDX-License-Identifier: MPL-2.0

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

fn main() {
	if let Err(e) = run() {
		eprintln!("{e:?}\n");
	}
}
