// SPDX-FileCopyrightText: Copyright (C) Nile Jocson <atraphaxiae@gmail.com>
// SPDX-License-Identifier: MPL-2.0

use std::{collections::HashMap, path::PathBuf};

use serde::{Deserialize, Serialize};

pub type Index = HashMap<String, IndexItem>;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IndexItem {
	leaf_module_path: PathBuf,
	managed_dir: PathBuf,
	managed_files: Vec<PathBuf>,
}
