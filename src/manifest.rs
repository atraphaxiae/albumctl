// SPDX-FileCopyrightText: Copyright (C) Nile Jocson <atraphaxiae@gmail.com>
// SPDX-License-Identifier: MPL-2.0

use std::{
	fs::{read_to_string, write},
	path::{Path, PathBuf},
};

use error_stack::ResultExt;
use serde::{Serialize, de::DeserializeOwned};
use thiserror::Error;
use toml::{from_str, to_string_pretty};

use crate::result::Result;

pub fn load_manifest<T: DeserializeOwned>(manifest_file: &Path) -> Result<T, ManifestError> {
	let error = || ManifestError::Load {
		manifest_file: manifest_file.to_path_buf(),
	};

	let serialized = read_to_string(manifest_file).change_context_lazy(error)?;
	let manifest = from_str(&serialized).change_context_lazy(error)?;

	Ok(manifest)
}

pub fn save_manifest<T: Serialize>(
	manifest: &T,
	manifest_file: &Path,
) -> Result<(), ManifestError> {
	let error = || ManifestError::Save {
		manifest_file: manifest_file.to_path_buf(),
	};

	let serialized = to_string_pretty(manifest).change_context_lazy(error)?;
	write(manifest_file, serialized).change_context_lazy(error)?;

	Ok(())
}

#[derive(Debug, Error)]
pub enum ManifestError {
	#[error("Could not load manifest from {manifest_file:?}")]
	Load { manifest_file: PathBuf },

	#[error("Could not save manifest to {manifest_file:?}")]
	Save { manifest_file: PathBuf },
}
