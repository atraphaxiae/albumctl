// SPDX-FileCopyrightText: Copyright (C) Nile Jocson <atraphaxiae@gmail.com>
// SPDX-License-Identifier: MPL-2.0

use std::{
	collections::HashMap,
	path::{Path, PathBuf},
};

use error_stack::ResultExt;
use thiserror::Error;

use crate::{
	incremental::Index,
	load::{LoadUnitsOutcome, load_index, load_units},
	result::Result,
};

pub fn build(source_dir: &Path, preset_name: &str, output_dir: &Path) -> Result<(), BuildError> {
	let error = || BuildError {
		source_dir: source_dir.to_path_buf(),
	};

	let previous_index = load_index(output_dir).change_context_lazy(error)?;
	let mut current_index = Index {
		preset: preset_name.to_string(),
		items: HashMap::new(),
	};

	let LoadUnitsOutcome {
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
