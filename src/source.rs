// SPDX-FileCopyrightText: Copyright (C) Nile Jocson <atraphaxiae@gmail.com>
// SPDX-License-Identifier: MPL-2.0

use std::{num::NonZeroUsize, path::PathBuf, time::Duration};

use serde::{Deserialize, Serialize};
use url::Url;

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum SourceFile {
	Copy {
		input_file: PathBuf,
		output_file: Option<PathBuf>,
	},
	Download {
		url: Url,
		output_file: PathBuf,
	},
	Single {
		input_file: PathBuf,
		disc_number: NonZeroUsize,
		track_number: NonZeroUsize,
	},
	Split {
		input_file: PathBuf,
		tracks: Vec<SplitTrack>,
	},
	Sacd {
		input_file: PathBuf,
		area: SacdArea,
		tracks: Vec<SacdTrack>,
	},
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SplitTrack {
	pub start_time: Option<Duration>,
	pub end_time: Option<Duration>,
	pub disc_number: NonZeroUsize,
	pub track_number: NonZeroUsize,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SacdArea {
	Stereo,
	Multichannel,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SacdTrack {
	pub sacd_track_number: NonZeroUsize,
	pub disc_number: NonZeroUsize,
	pub track_number: NonZeroUsize,
}
