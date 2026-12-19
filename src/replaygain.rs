// SPDX-FileCopyrightText: Copyright (C) Nile Jocson <atraphaxiae@gmail.com>
// SPDX-License-Identifier: MPL-2.0

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Replaygain {
	pub album_gain: bool,
	pub target_lufs: f32,
	pub clip_mode: ClipMode,

	#[serde(default)]
	pub extra_args: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClipMode {
	Disabled,
	PositiveGain,
	AlwaysEnabled,
}
