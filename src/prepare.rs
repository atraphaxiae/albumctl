// SPDX-FileCopyrightText: Copyright (C) Nile Jocson <atraphaxiae@gmail.com>
// SPDX-License-Identifier: MPL-2.0

use std::{fs::create_dir_all, path::Path};

use error_stack::ResultExt;
use thiserror::Error;

use crate::{index::Index, manifest::load_manifest, result::Result};

pub fn create_output_dir(output_dir: &Path) -> Result<(), PrepareError> {
	create_dir_all(output_dir).change_context(PrepareError::CreateOutputDir)?;

	Ok(())
}

// Load index if it exists, return None if it doesn't, fatal error if uncertain
pub fn load_index(output_dir: &Path) -> Result<Option<Index>, PrepareError> {
	let index_file = output_dir.join("index.toml");
	match index_file.try_exists() {
		Ok(true) => Ok(load_manifest(&index_file).change_context(PrepareError::LoadIndex)?),
		Ok(false) => Ok(None),
		Err(e) => Err(e).change_context(PrepareError::LoadIndex)?,
	}
}

#[derive(Debug, Error)]
pub enum PrepareError {
	#[error("Could not create output directory")]
	CreateOutputDir,

	#[error("Could not load previous build index")]
	LoadIndex,
}
