// SPDX-FileCopyrightText: Copyright (C) Nile Jocson <atraphaxiae@gmail.com>
// SPDX-License-Identifier: MPL-2.0

use std::path::PathBuf;

use thiserror::Error;

use crate::result::Result;

pub fn build(
	source_dir: PathBuf,
	output_dir: PathBuf,
	preset_name: String,
) -> Result<(), CommandError> {
	// 1. Create the output directory and load the previous build index

	// 2. Load all units of the source library, get the selected preset, validate against tools

	// 3. Check if tracklists and source files match

	// 4. Compute all unit output directories and files, checking for duplicates

	// 5. Compute all unit fingerprints, including the selected preset in the fingerprints

	// 6. Mark all index items with missing output files as "rebuild"

	// 7. Mark all units whose fingerprint match an index item as "skip"

	// 8. Mark all index items whose leaf module is under/exactly a module which failed to load as
	//    "ignore when cleaning"

	// 9. Clean the output directory

	// 10. Copy unit source files to the unit build dir

	// 11. Process in this order: source file download/convert -> transcode -> replaygain -> tag

	// 12. Rename and move built files to corresponding unit output dir

	// 13. Delete all unit build dirs, show a final build report

	Ok(())
}

pub fn check(
	source_dir: PathBuf,
	output_dir: PathBuf,
	preset_name: String,
) -> Result<(), CommandError> {
	// 1. Load all units of the source library, get the selected preset, validate against tools

	// 2. Check if tracklists and source files match

	// 3. Compute all unit output directories and files, checking for duplicates

	// 4. Compute all unit fingerprints, including the selected preset in the fingerprints

	Ok(())
}

#[derive(Debug, Error)]
pub enum CommandError {
	#[error("Failed to build source music library {source_dir:?}")]
	Build { source_dir: PathBuf },

	#[error("Failed to check source music library {source_dir:?}")]
	Check { source_dir: PathBuf },
}
