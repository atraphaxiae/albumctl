// SPDX-FileCopyrightText: Copyright (C) Nile Jocson <atraphaxiae@gmail.com>
// SPDX-License-Identifier: MPL-2.0

use std::path::{Path, PathBuf};

use thiserror::Error;

use crate::result::Result;

pub fn build(source_dir: &Path, preset_name: &str, output_dir: &Path) -> Result<(), BuildError> {
	Ok(())
}

#[derive(Debug, Error)]
#[error("Failed to build source directory {source_dir:?}")]
pub struct BuildError {
	source_dir: PathBuf,
}
