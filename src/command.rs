// SPDX-FileCopyrightText: Copyright (C) Nile Jocson <atraphaxiae@gmail.com>
// SPDX-License-Identifier: MPL-2.0

use std::path::PathBuf;

use thiserror::Error;

use crate::result::Result;

pub fn build(
	source_dir: PathBuf,
	output_dir: PathBuf,
	preset_name: String,
) -> Result<(), CommandError> {
	Ok(())
}

pub fn check(
	source_dir: PathBuf,
	output_dir: PathBuf,
	preset_name: String,
) -> Result<(), CommandError> {
	Ok(())
}

#[derive(Debug, Error)]
pub enum CommandError {
	#[error("Failed to build source music library {source_dir:?}")]
	Build { source_dir: PathBuf },

	#[error("Failed to check source music library {source_dir:?}")]
	Check { source_dir: PathBuf },
}
