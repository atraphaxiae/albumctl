// SPDX-FileCopyrightText: Copyright (C) Nile Jocson <atraphaxiae@gmail.com>
// SPDX-License-Identifier: MPL-2.0

use std::{
	collections::{HashMap, HashSet},
	fs::create_dir_all,
	path::{Component, Path, PathBuf},
};

use blake3::Hasher;
use error_stack::ResultExt;
use rmp_serde::to_vec;
use thiserror::Error;

use crate::{
	incremental::Index,
	manifest::load_manifest,
	module::{Contents, Disc, Metadata, Module, Settings, Preset, RootModule, Tools},
	result::Result,
	source::SourceFile,
	unit::Unit,
};

pub fn load_index(output_dir: &Path) -> Result<Option<Index>, LoadError> {
	create_dir_all(output_dir).change_context_lazy(|| LoadError::CreateOutputDir {
		output_dir: output_dir.to_path_buf(),
	})?;

	let index_file = output_dir.join("index.toml");
	match index_file.try_exists() {
		Ok(true) => Ok(Some(load_manifest(&index_file).change_context_lazy(
			|| LoadError::LoadIndex {
				output_dir: output_dir.to_path_buf(),
			},
		)?)),

		Ok(false) => Ok(None),

		Err(e) => Err(e).change_context_lazy(|| LoadError::LoadIndex {
			output_dir: output_dir.to_path_buf(),
		}),
	}
}

pub fn load_units(source_dir: &Path, preset_name: &str) -> Result<LoadUnitsOutcome, LoadError> {
	let RootModule {
		settings,
		tools,
		mut presets,
		metadata: root_metadata,
		contents: root_contents,
	} = load_manifest::<RootModule>(&source_dir.join("albumctl.toml"))
		.change_context_lazy(|| LoadError::LoadRoot)?;

	let Some(preset) = presets.remove(preset_name) else {
		return Err(LoadError::UndefinedPreset {
			preset_name: preset_name.to_string(),
		}
		.into());
	};

	if preset.transcode.is_some() && tools.ffmpeg.is_none() {
		return Err(LoadError::MissingFfmpegForTranscode {
			preset_name: preset_name.to_string(),
		}
		.into());
	}

	if preset.replaygain.is_some() && tools.rsgain.is_none() {
		return Err(LoadError::MissingRsgainForReplayGain {
			preset_name: preset_name.to_string(),
		}
		.into());
	}

	check_child_modules(None, &root_contents.modules)?;

	let mut failed_module_dirs = Vec::new();
	let mut loaded_units = HashMap::new();
	for child_module_dir in &root_contents.modules {
		if let Err(e) = recurse_modules(
			source_dir,
			child_module_dir,
			&tools,
			&preset,
			&root_metadata,
			None,
			&mut failed_module_dirs,
			&mut loaded_units,
		) {
			failed_module_dirs.push(child_module_dir.clone());
			eprintln!("{e:?}\n");
		}
	}

	Ok(LoadUnitsOutcome {
		settings,
		tools,
		preset,
		failed_module_dirs,
		loaded_units,
	})
}

#[derive(Debug)]
pub struct LoadUnitsOutcome {
	pub settings: Settings,
	pub tools: Tools,
	pub preset: Preset,
	pub failed_module_dirs: Vec<PathBuf>,
	pub loaded_units: HashMap<String, Unit>,
}

pub fn recurse_modules(
	source_dir: &Path,
	module_dir: &Path,
	tools: &Tools,
	preset: &Preset,
	parent_metadata: &Metadata,
	parent_discs: Option<&[Disc]>,
	failed_module_dirs: &mut Vec<PathBuf>,
	loaded_units: &mut HashMap<String, Unit>,
) -> Result<(), LoadError> {
	let module = load_manifest::<Module>(&source_dir.join(module_dir).join("module.toml"))
		.change_context_lazy(|| LoadError::LoadModule {
			module_dir: module_dir.to_path_buf(),
		})?;

	let metadata = parent_metadata
		.iter()
		.chain(module.metadata.iter())
		.map(|(key, value)| (key.clone(), value.clone()))
		.collect::<Metadata>();

	let discs = module.discs.as_deref().or(parent_discs);

	match module.contents {
		Contents::Modules(child_module_dirs) => {
			check_child_modules(Some(module_dir), &child_module_dirs)?;
			for child_module_dir in &child_module_dirs {
				let child_module_dir = module_dir.join(child_module_dir);
				if let Err(e) = recurse_modules(
					source_dir,
					&child_module_dir,
					tools,
					preset,
					&metadata,
					discs,
					failed_module_dirs,
					loaded_units,
				) {
					failed_module_dirs.push(child_module_dir);
					eprintln!("{e:?}\n")
				}
			}
		}

		Contents::SourceFiles(source_files) => {
			let Some(discs) = discs else {
				return Err(LoadError::NoEffectiveTracklist {
					leaf_module_dir: module_dir.to_path_buf(),
				}
				.into());
			};

			for source_file in &source_files {
				match source_file {
					SourceFile::Split { input_file, .. } if tools.ffmpeg.is_none() => {
						return Err(LoadError::MissingFfmpegForSplit {
							module_dir: module_dir.to_path_buf(),
							input_file: input_file.clone(),
						}
						.into());
					}

					SourceFile::Sacd { input_file, .. } if tools.sacd_extract.is_none() => {
						return Err(LoadError::MissingSacdExtractForSacd {
							module_dir: module_dir.to_path_buf(),
							input_file: input_file.clone(),
						}
						.into());
					}

					_ => (),
				}
			}

			let loaded_unit = Unit {
				leaf_module_dir: module_dir.to_path_buf(),
				effective_metadata: metadata,
				effective_discs: discs.to_vec(),
				source_files,
			};

			let fingerprint = compute_fingerprint(preset, &loaded_unit)?;
			loaded_units.insert(fingerprint, loaded_unit);
		}
	}

	Ok(())
}

pub fn check_child_modules(
	module_dir: Option<&Path>,
	child_module_dirs: &[PathBuf],
) -> Result<(), LoadError> {
	for child_module_dir in child_module_dirs {
		let mut components = child_module_dir.components();
		if !matches!(
			(components.next(), components.next()),
			(Some(Component::Normal(_)), None)
		) {
			match module_dir {
				Some(module_dir) => {
					return Err(LoadError::InvalidChildModulePath {
						module_dir: module_dir.to_path_buf(),
						child_module_dir: child_module_dir.clone(),
					}
					.into());
				}
				None => {
					return Err(LoadError::InvalidRootChildModulePath {
						child_module_dir: child_module_dir.clone(),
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
				Some(module_dir) => {
					return Err(LoadError::DuplicateChildModule {
						module_dir: module_dir.to_path_buf(),
						child_module_dir: child_module_dir.clone(),
					}
					.into());
				}
				None => {
					return Err(LoadError::DuplicateRootChildModule {
						child_module_dir: child_module_dir.clone(),
					}
					.into());
				}
			}
		}
	}

	Ok(())
}

pub fn compute_fingerprint(preset: &Preset, unit: &Unit) -> Result<String, LoadError> {
	let error = || LoadError::ComputeFingerprint {
		leaf_module_dir: unit.leaf_module_dir.clone(),
	};

	let mut hasher = Hasher::new();
	hasher.update(&to_vec(preset).change_context_lazy(error)?);
	hasher.update(&to_vec(unit).change_context_lazy(error)?);

	Ok(hasher.finalize().to_string())
}

#[derive(Debug, Error)]
pub enum LoadError {
	#[error("Could not create output directory {output_dir:?}")]
	CreateOutputDir { output_dir: PathBuf },

	#[error("Could not load build index for output directory {output_dir:?}")]
	LoadIndex { output_dir: PathBuf },

	#[error("Could not load root module")]
	LoadRoot,

	#[error("Root module does not define a preset named {preset_name:?}")]
	UndefinedPreset { preset_name: String },

	#[error(
		"Root module defines transcode settings for selected preset {preset_name:?} but no ffmpeg command is supplied"
	)]
	MissingFfmpegForTranscode { preset_name: String },

	#[error(
		"Root module defines ReplayGain settings for selected preset {preset_name:?} but no rsgain command is supplied"
	)]
	MissingRsgainForReplayGain { preset_name: String },

	#[error("Could not load module {module_dir:?}")]
	LoadModule { module_dir: PathBuf },

	#[error(
		"Leaf module {leaf_module_dir:?} declares source files but no tracklist was found in it or any of its ancestors"
	)]
	NoEffectiveTracklist { leaf_module_dir: PathBuf },

	#[error(
		"Module {module_dir:?} declares input file {input_file:?} as a split source file but no ffmpeg command is supplied"
	)]
	MissingFfmpegForSplit {
		module_dir: PathBuf,
		input_file: PathBuf,
	},

	#[error(
		"Module {module_dir:?} declares input file {input_file:?} as an SACD source file but no sacd_extract command is supplied"
	)]
	MissingSacdExtractForSacd {
		module_dir: PathBuf,
		input_file: PathBuf,
	},

	#[error("Could not compute fingerprint of leaf module {leaf_module_dir:?}")]
	ComputeFingerprint { leaf_module_dir: PathBuf },

	#[error("Root module contains an invalid child module path {child_module_dir:?}")]
	InvalidRootChildModulePath { child_module_dir: PathBuf },

	#[error("Root module declares child module {child_module_dir:?} more than once")]
	DuplicateRootChildModule { child_module_dir: PathBuf },

	#[error("Module {module_dir:?} contains an invalid child module path {child_module_dir:?}")]
	InvalidChildModulePath {
		module_dir: PathBuf,
		child_module_dir: PathBuf,
	},

	#[error("Module {module_dir:?} declares child module {child_module_dir:?} more than once")]
	DuplicateChildModule {
		module_dir: PathBuf,
		child_module_dir: PathBuf,
	},
}
