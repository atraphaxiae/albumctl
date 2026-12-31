// SPDX-FileCopyrightText: Copyright (C) Nile Jocson <atraphaxiae@gmail.com>
// SPDX-License-Identifier: MPL-2.0

use std::{
	collections::HashSet,
	fs::create_dir_all,
	path::{Component, Path, PathBuf},
};

use error_stack::ResultExt;
use thiserror::Error;

use crate::{
	index::Index,
	manifest::load_manifest,
	module::{Contents, Disc, Metadata, Module, Preset, RootModule, SourceFile, Tools},
	result::Result,
	unit::Unit,
};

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

pub fn load_units(source_dir: &Path, preset_name: &str) -> Result<LoadUnitsOutcome, PrepareError> {
	let root_manifest_file = source_dir.join("albumctl.toml");
	let RootModule {
		tools,
		mut presets,
		metadata,
		contents,
	} = load_manifest(&root_manifest_file).change_context(PrepareError::LoadRootModule)?;

	if presets.is_empty() {
		return Err(PrepareError::NoPresets.into());
	}

	let Some(preset) = presets.remove(preset_name) else {
		return Err(PrepareError::PresetNotFound {
			preset_name: preset_name.to_string(),
		}
		.into());
	};

	if preset.transcode.is_some() && tools.ffmpeg.is_none() {
		return Err(PrepareError::NoFfmpegForTranscode {
			preset_name: preset_name.to_string(),
		}
		.into());
	}

	if preset.replaygain.is_some() && tools.rsgain.is_none() {
		return Err(PrepareError::NoRsgainForReplayGain {
			preset_name: preset_name.to_string(),
		}
		.into());
	}

	check_child_module_dirs(None, &contents.modules)?;

	let mut loaded_units = Vec::new();
	let mut failed_module_dirs = Vec::new();
	for child_module_dir in contents.modules {
		if let Err(e) = recurse_modules(
			source_dir,
			&child_module_dir,
			&tools,
			&metadata,
			None,
			&mut loaded_units,
			&mut failed_module_dirs,
		) {
			failed_module_dirs.push(child_module_dir);
			eprintln!("{e:?}");
		}
	}

	Ok(LoadUnitsOutcome {
		tools,
		preset,
		loaded_units,
		failed_module_dirs,
	})
}

fn recurse_modules(
	source_dir: &Path,
	module_dir: &Path,
	tools: &Tools,
	parent_metadata: &Metadata,
	parent_discs: Option<&[Disc]>,
	loaded_units: &mut Vec<Unit>,
	failed_module_dirs: &mut Vec<PathBuf>,
) -> Result<(), PrepareError> {
	let manifest_file = source_dir.join(module_dir).join("module.toml");
	let Module {
		metadata,
		discs,
		contents,
	} = load_manifest(&manifest_file).change_context_lazy(|| PrepareError::LoadModule {
		module_dir: module_dir.to_path_buf(),
	})?;

	let metadata = parent_metadata
		.iter()
		.chain(metadata.iter())
		.map(|(key, value)| (key.clone(), value.clone()))
		.collect();

	let discs = discs.as_deref().or(parent_discs);

	match contents {
		Contents::Modules(child_module_dirs) => {
			check_child_module_dirs(Some(module_dir), &child_module_dirs)?;
			for child_module_dir in child_module_dirs {
				let child_module_dir = module_dir.join(child_module_dir);
				if let Err(e) = recurse_modules(
					source_dir,
					&child_module_dir,
					tools,
					&metadata,
					discs,
					loaded_units,
					failed_module_dirs,
				) {
					failed_module_dirs.push(child_module_dir);
					eprintln!("{e:?}");
				}
			}
		}

		Contents::SourceFiles(source_files) => {
			let Some(discs) = discs else {
				return Err(PrepareError::NoEffectiveTracklist {
					leaf_module_dir: module_dir.to_path_buf(),
				}
				.into());
			};

			for source_file in &source_files {
				match source_file {
					SourceFile::Split { input_file, .. } if tools.ffmpeg.is_none() => {
						return Err(PrepareError::NoFfmpegForSplit {
							leaf_module_dir: module_dir.to_path_buf(),
							input_file: input_file.clone(),
						}
						.into());
					}
					SourceFile::Sacd { input_file, .. } if tools.sacd_extract.is_none() => {
						return Err(PrepareError::NoSacdExtractForSacd {
							leaf_module_dir: module_dir.to_path_buf(),
							input_file: input_file.clone(),
						}
						.into());
					}
					_ => (),
				}
			}

			loaded_units.push(Unit {
				leaf_module_dir: module_dir.to_path_buf(),
				effective_metadata: metadata,
				effective_discs: discs.to_vec(),
				source_files,
			});
		}
	}

	Ok(())
}

fn check_child_module_dirs(
	module_dir: Option<&Path>,
	child_module_dirs: &[PathBuf],
) -> Result<(), PrepareError> {
	for child_module_dir in child_module_dirs {
		let mut components = child_module_dir.components();
		if !matches!(
			(components.next(), components.next()),
			(Some(Component::Normal(_)), None)
		) {
			match module_dir {
				None => {
					return Err(PrepareError::InvalidRootChildModuleDir {
						child_module_dir: child_module_dir.to_path_buf(),
					}
					.into());
				}
				Some(module_dir) => {
					return Err(PrepareError::InvalidChildModuleDir {
						module_dir: module_dir.to_path_buf(),
						child_module_dir: child_module_dir.to_path_buf(),
					}
					.into());
				}
			}
		}
	}

	let mut set = HashSet::new();
	for child_module_dir in child_module_dirs {
		if !set.insert(child_module_dir) {
			match module_dir {
				None => {
					return Err(PrepareError::DuplicateRootChildModule {
						child_module_dir: child_module_dir.to_path_buf(),
					}
					.into());
				}
				Some(module_dir) => {
					return Err(PrepareError::DuplicateChildModule {
						module_dir: module_dir.to_path_buf(),
						child_module_dir: child_module_dir.to_path_buf(),
					}
					.into());
				}
			}
		}
	}

	Ok(())
}

#[derive(Debug)]
pub struct LoadUnitsOutcome {
	pub tools: Tools,
	pub preset: Preset,
	pub loaded_units: Vec<Unit>,
	pub failed_module_dirs: Vec<PathBuf>,
}

#[derive(Debug, Error)]
pub enum PrepareError {
	#[error("Could not create output directory")]
	CreateOutputDir,

	#[error("Could not load previous build index")]
	LoadIndex,

	#[error("Could not load root module")]
	LoadRootModule,

	#[error("No presets were defined")]
	NoPresets,

	#[error("Preset {preset_name:?} was not found")]
	PresetNotFound { preset_name: String },

	#[error("Preset {preset_name:?} defines transcode settings but no ffmpeg command was given")]
	NoFfmpegForTranscode { preset_name: String },

	#[error("Preset {preset_name:?} defines ReplayGain settings but no rsgain command was given")]
	NoRsgainForReplayGain { preset_name: String },

	#[error("Could not load module {module_dir:?}")]
	LoadModule { module_dir: PathBuf },

	#[error(
		"Leaf module {leaf_module_dir:?} declares source files but no tracklist was found in it or any of its ancestors"
	)]
	NoEffectiveTracklist { leaf_module_dir: PathBuf },

	#[error(
		"Leaf module {leaf_module_dir:?} declares {input_file:?} as a split source file but no ffmpeg command was given"
	)]
	NoFfmpegForSplit {
		leaf_module_dir: PathBuf,
		input_file: PathBuf,
	},

	#[error(
		"Leaf module {leaf_module_dir:?} declares {input_file:?} as an SACD source file but no sacd_extract command was given"
	)]
	NoSacdExtractForSacd {
		leaf_module_dir: PathBuf,
		input_file: PathBuf,
	},

	#[error("Root module declares an invalid child module {child_module_dir:?}")]
	InvalidRootChildModuleDir { child_module_dir: PathBuf },

	#[error("Module {module_dir:?} declares an invalid child module {child_module_dir:?}")]
	InvalidChildModuleDir {
		module_dir: PathBuf,
		child_module_dir: PathBuf,
	},

	#[error("Root module declares child module {child_module_dir:?} more than once")]
	DuplicateRootChildModule { child_module_dir: PathBuf },

	#[error("Module {module_dir:?} declares child module {child_module_dir:?} more than once")]
	DuplicateChildModule {
		module_dir: PathBuf,
		child_module_dir: PathBuf,
	},
}
