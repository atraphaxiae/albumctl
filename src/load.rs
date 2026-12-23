// SPDX-FileCopyrightText: Copyright (C) Nile Jocson <atraphaxiae@gmail.com>
// SPDX-License-Identifier: MPL-2.0

use std::{
	collections::HashSet,
	path::{Component, Path, PathBuf},
};

use error_stack::ResultExt;
use thiserror::Error;

use crate::{
	manifest::load_manifest,
	module::{Contents, Disc, Metadata, Module, Preset, RootModule, Tools},
	result::Result,
	unit::Unit,
};

pub fn load_units(source_dir: &Path, preset_name: &str) -> Result<LoadUnitsOutcome, LoadError> {
	let mut root_module = load_manifest::<RootModule>(&source_dir.join("albumctl.toml"))
		.change_context_lazy(|| {
			LoadError::LoadRoot {
				root_module_dir: source_dir.to_path_buf(),
			}
			.into()
		})?;

	let Some(preset) = root_module.presets.remove(preset_name) else {
		return Err(LoadError::UndefinedPreset {
			root_module_dir: source_dir.to_path_buf(),
			preset_name: preset_name.to_string(),
		}
		.into());
	};

	if preset.transcode.is_some() && root_module.tools.ffmpeg.is_none() {
		return Err(LoadError::MissingFfmpegForTranscode {
			root_module_dir: source_dir.to_path_buf(),
			preset_name: preset_name.to_string(),
		}
		.into());
	}

	if preset.replaygain.is_some() && root_module.tools.rsgain.is_none() {
		return Err(LoadError::MissingRsgainForReplayGain {
			root_module_dir: source_dir.to_path_buf(),
			preset_name: preset_name.to_string(),
		}
		.into());
	}

	check_child_modules(source_dir, &root_module.contents.modules)?;

	let mut loaded_units = Vec::new();
	for child_module_dir in root_module.contents.modules {
		if let Err(e) = recurse_modules(
			&child_module_dir,
			&root_module.metadata,
			None,
			&mut loaded_units,
		) {
			eprintln!("{e:?}\n");
		}
	}

	Ok(LoadUnitsOutcome {
		tools: root_module.tools,
		preset,
		loaded_units,
	})
}

#[derive(Debug)]
pub struct LoadUnitsOutcome {
	pub tools: Tools,
	pub preset: Preset,
	pub loaded_units: Vec<Unit>,
}

pub fn recurse_modules(
	module_dir: &Path,
	parent_metadata: &Metadata,
	parent_discs: Option<&[Disc]>,
	loaded_units: &mut Vec<Unit>,
) -> Result<(), LoadError> {
	let module =
		load_manifest::<Module>(&module_dir.join("module.toml")).change_context_lazy(|| {
			LoadError::LoadModule {
				module_dir: module_dir.to_path_buf(),
			}
			.into()
		})?;
	let metadata = parent_metadata
		.iter()
		.chain(module.metadata.iter())
		.map(|(key, value)| (key.clone(), value.clone()))
		.collect::<Metadata>();

	let discs = module.discs.as_deref().or(parent_discs);

	match module.contents {
		Contents::Modules(child_module_dirs) => {
			check_child_modules(module_dir, &child_module_dirs)?;
			for child_module_dir in child_module_dirs {
				if let Err(e) = recurse_modules(
					&module_dir.join(child_module_dir),
					&metadata,
					discs,
					loaded_units,
				) {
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

pub fn check_child_modules(
	module_dir: &Path,
	child_module_dirs: &[PathBuf],
) -> Result<(), LoadError> {
	for child_module_dir in child_module_dirs {
		let mut components = child_module_dir.components();
		if !matches!(
			(components.next(), components.next()),
			(Some(Component::Normal(_)), None)
		) {
			return Err(LoadError::InvalidChildModulePath {
				module_dir: module_dir.to_path_buf(),
				child_module_dir: child_module_dir.clone(),
			}
			.into());
		}
	}

	let mut set = HashSet::new();
	for child_module_dir in child_module_dirs {
		if !set.insert(child_module_dir) {
			return Err(LoadError::DuplicateChildModule {
				module_dir: module_dir.to_path_buf(),
				child_module_dir: child_module_dir.clone(),
			}
			.into());
		}
	}

	Ok(())
}

#[derive(Debug, Error)]
pub enum LoadError {
	#[error("Could not load root module {root_module_dir:?}")]
	LoadRoot { root_module_dir: PathBuf },

	#[error("Root module {root_module_dir:?} does not define a preset named {preset_name:?}")]
	UndefinedPreset {
		root_module_dir: PathBuf,
		preset_name: String,
	},

	#[error(
		"Root module {root_module_dir:?} defines transcode options for selected preset {preset_name:?} but no ffmpeg command is supplied"
	)]
	MissingFfmpegForTranscode {
		root_module_dir: PathBuf,
		preset_name: String,
	},

	#[error(
		"Root module {root_module_dir:?} defines ReplayGain options for selected preset {preset_name:?} but no rsgain command is supplied"
	)]
	MissingRsgainForReplayGain {
		root_module_dir: PathBuf,
		preset_name: String,
	},

	#[error("Could not load module {module_dir:?}")]
	LoadModule { module_dir: PathBuf },

	#[error(
		"Leaf module {leaf_module_dir:?} declares source files but no tracklist was found in it or any of its ancestors"
	)]
	NoEffectiveTracklist { leaf_module_dir: PathBuf },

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
