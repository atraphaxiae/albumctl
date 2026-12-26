// SPDX-FileCopyrightText: Copyright (C) Nile Jocson <atraphaxiae@gmail.com>
// SPDX-License-Identifier: MPL-2.0

use std::path::{Path, PathBuf};

use error_stack::ResultExt;
use thiserror::Error;

use crate::{
	load::{LoadUnitsOutcome, load_index, load_units},
	result::Result,
};

pub fn build(source_dir: &Path, output_dir: &Path, preset_name: &str) -> Result<(), BuildError> {
	let error = || BuildError {
		source_dir: source_dir.to_path_buf(),
	};

	let previous_index = load_index(output_dir).change_context_lazy(error)?;

	let LoadUnitsOutcome {
		settings,
		tools,
		preset,
		failed_module_dirs,
		loaded_units,
	} = load_units(source_dir, preset_name).change_context_lazy(error)?;

	Ok(())
}

#[derive(Debug, Error)]
#[error("Failed to build source directory {source_dir:?}")]
pub struct BuildError {
	source_dir: PathBuf,
}
