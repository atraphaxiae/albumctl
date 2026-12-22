// SPDX-FileCopyrightText: Copyright (C) Nile Jocson <atraphaxiae@gmail.com>
// SPDX-License-Identifier: MPL-2.0

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::{
	module::{Disc, Metadata},
	source::SourceFile,
};

#[derive(Debug, Serialize)]
pub struct Unit {
	leaf_module_dir: PathBuf,
	effective_metadata: Metadata,
	effective_discs: Vec<Disc>,
	source_files: Vec<SourceFile>,
}
