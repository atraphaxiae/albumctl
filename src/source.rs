// SPDX-FileCopyrightText: Copyright (C) Nile Jocson <atraphaxiae@gmail.com>
// SPDX-License-Identifier: MPL-2.0

use std::{num::NonZeroUsize, path::PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum SourceFile {
	Copy {
		input_file: PathBuf,
		output_file: Option<PathBuf>,
	},
	Single {
		input_file: PathBuf,
		disc_number: NonZeroUsize,
		track_number: NonZeroUsize,
	},
}
