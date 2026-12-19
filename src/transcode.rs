// SPDX-FileCopyrightText: Copyright (C) Nile Jocson <atraphaxiae@gmail.com>
// SPDX-License-Identifier: MPL-2.0

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Transcode {
	pub target_format: String,
	pub sample_rate: u32,
	pub sample_format: String,

	#[serde(default)]
	pub extra_args: Vec<String>,
}
