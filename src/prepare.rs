// SPDX-FileCopyrightText: Copyright (C) Nile Jocson <atraphaxiae@gmail.com>
// SPDX-License-Identifier: MPL-2.0

use std::{fs::create_dir_all, path::Path};

use error_stack::ResultExt;
use thiserror::Error;

use crate::result::Result;

pub fn create_output_dir(output_dir: &Path) -> Result<(), PrepareError> {
	create_dir_all(output_dir).change_context(PrepareError::CreateOutputDir)?;

	Ok(())
}

#[derive(Debug, Error)]
pub enum PrepareError {
	#[error("Could not create output directory")]
	CreateOutputDir,
}
