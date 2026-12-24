// SPDX-FileCopyrightText: Copyright (C) Nile Jocson <atraphaxiae@gmail.com>
// SPDX-License-Identifier: MPL-2.0

use std::{
	fs::{self, OpenOptions, write},
	io,
	path::{Path, PathBuf},
};

use error_stack::ResultExt;
use serde::{Serialize, de::DeserializeOwned};
use thiserror::Error;
use toml::{from_str, to_string_pretty};

use crate::result::Result;

pub fn load_manifest<T: DeserializeOwned>(manifest_file: &Path) -> Result<T, ManifestError> {
	let error = || ManifestError::LoadManifest {
		manifest_file: manifest_file.to_path_buf(),
	};

	let data = fs::read_to_string(manifest_file).change_context_lazy(error)?;

	let manifest = from_str(&data).change_context_lazy(error)?;

	Ok(manifest)
}

pub fn load_or_create_manifest<T>(manifest_file: &Path) -> Result<T, ManifestError>
where
	T: DeserializeOwned + Default,
{
	let error = || ManifestError::LoadOrCreateManifest {
		manifest_file: manifest_file.to_path_buf(),
	};

	let file = OpenOptions::new()
		.read(true)
		.write(true)
		.create(true)
		.open(manifest_file)
		.change_context_lazy(error)?;

	let data = io::read_to_string(file).change_context_lazy(error)?;

	let manifest = from_str(&data).change_context_lazy(error)?;

	Ok(manifest)
}

pub fn save_manifest<T: Serialize>(
	manifest_file: &Path,
	manifest: &T,
) -> Result<(), ManifestError> {
	let error = || ManifestError::SaveManifest {
		manifest_file: manifest_file.to_path_buf(),
	};

	let data = to_string_pretty(manifest).change_context_lazy(error)?;

	write(manifest_file, data).change_context_lazy(error)?;

	Ok(())
}

#[derive(Debug, Error)]
pub enum ManifestError {
	#[error("Could not load manifest from {manifest_file:?}")]
	LoadManifest { manifest_file: PathBuf },

	#[error("Could not load manifest from or create manifest file at {manifest_file:?}")]
	LoadOrCreateManifest { manifest_file: PathBuf },

	#[error("Could not save manifest to {manifest_file:?}")]
	SaveManifest { manifest_file: PathBuf },
}
