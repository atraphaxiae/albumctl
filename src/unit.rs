// SPDX-FileCopyrightText: Copyright (C) Nile Jocson <atraphaxiae@gmail.com>
// SPDX-License-Identifier: MPL-2.0

use std::path::PathBuf;

use serde::Serialize;

use crate::{
	module::{Disc, Metadata},
	source::SourceFile,
};

#[derive(Debug, Serialize)]
pub struct Unit {
	pub leaf_module_dir: PathBuf,
	pub effective_metadata: Metadata,
	pub effective_discs: Vec<Disc>,
	pub source_files: Vec<SourceFile>,
}
