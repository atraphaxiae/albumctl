// SPDX-FileCopyrightText: Copyright (C) Nile Jocson <atraphaxiae@gmail.com>
// SPDX-License-Identifier: MPL-2.0

use std::path::PathBuf;

use blake3::Hasher;
use error_stack::ResultExt;
use rmp_serde::to_vec;
use serde::Serialize;
use thiserror::Error;

use crate::{
	module::{Disc, Metadata, Preset},
	result::Result,
	source::SourceFile,
};

#[derive(Debug, Serialize)]
pub struct Unit {
	pub leaf_module_dir: PathBuf,
	pub effective_metadata: Metadata,
	pub effective_discs: Vec<Disc>,
	pub source_files: Vec<SourceFile>,
}

impl Unit {
	pub fn compute_build_hash(&self, preset: &Preset) -> Result<String, UnitError> {
		let error = || UnitError::ComputeBuildHash {
			leaf_module_dir: self.leaf_module_dir.to_path_buf(),
		};

		let mut hasher = Hasher::new();
		hasher.update(&to_vec(self).change_context_lazy(error)?);
		hasher.update(&to_vec(preset).change_context_lazy(error)?);

		Ok(hasher.finalize().to_string())
	}
}

#[derive(Debug, Error)]
pub enum UnitError {
	#[error("Could not generate build hash for unit of leaf module {leaf_module_dir:?}")]
	ComputeBuildHash { leaf_module_dir: PathBuf },
}
