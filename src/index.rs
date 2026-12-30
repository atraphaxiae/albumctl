// SPDX-FileCopyrightText: Copyright (C) Nile Jocson <atraphaxiae@gmail.com>
// SPDX-License-Identifier: MPL-2.0

use std::{collections::HashMap, path::PathBuf};

use blake3::Hash;
use serde::{Deserialize, Serialize};

use crate::module::Preset;

#[derive(Debug, Serialize, Deserialize)]
pub struct Index {
	pub preset: Preset,
	pub outputs: HashMap<Hash, Item>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Item {
	pub leaf_module_dir: PathBuf,
	pub unit_output_dir: PathBuf,
	pub unit_output_files: Vec<PathBuf>,
}
