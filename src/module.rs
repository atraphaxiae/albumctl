// SPDX-FileCopyrightText: Copyright (C) Nile Jocson <atraphaxiae@gmail.com>
// SPDX-License-Identifier: MPL-2.0

use std::{
	collections::BTreeMap,
	num::{NonZeroU32, NonZeroUsize},
	path::PathBuf,
	time::Duration,
};

use nonempty_collections::{NEMap, NEVec};
use ordered_float::NotNan;
use serde::{Deserialize, Serialize};
use url::Url;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RootModule {
	pub tools: Tools,
	pub presets: NEMap<String, Preset>,
	pub metadata: Metadata,
	pub contents: RootContents,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tools {
	pub ffmpeg: Option<PathBuf>,
	pub rsgain: Option<PathBuf>,
	pub sacd_extract: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Preset {
	pub transcode: Option<Transcode>,
	pub replaygain: Option<ReplayGain>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Transcode {
	pub target_format: String,
	pub sample_rate: NonZeroU32,
	pub sample_format: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReplayGain {
	pub album_gain: bool,
	pub target_lufs: NotNan<f32>,
	pub clip_mode: ClipMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClipMode {
	Never,
	PositiveGain,
	Always,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RootContents {
	pub modules: NEVec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Module {
	pub metadata: Metadata,
	pub discs: Option<Vec<Disc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Disc {
	#[serde(default)]
	pub metadata: Metadata,
	pub tracks: Vec<Track>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Track {
	pub metadata: Metadata,
}

pub type Metadata = BTreeMap<String, Value>;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Value {
	Single(String),
	Multiple(Vec<String>),
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Contents {
	Modules(NEVec<PathBuf>),
	SourceFiles(NEVec<SourceFile>),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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
	Track {
		input_file: PathBuf,
		disc_number: NonZeroUsize,
		track_number: NonZeroUsize,
	},
	Split {
		input_file: PathBuf,
		tracks: NEVec<SplitTrack>,
	},
	Sacd {
		input_file: PathBuf,
		area: SacdArea,
		tracks: NEVec<SacdTrack>,
	},
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SplitTrack {
	pub start_time: Option<Duration>,
	pub end_time: Option<Duration>,
	pub disc_number: NonZeroUsize,
	pub track_number: NonZeroUsize,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SacdArea {
	Stereo,
	Multichannel,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SacdTrack {
	pub sacd_track_number: NonZeroUsize,
	pub disc_number: NonZeroUsize,
	pub track_number: NonZeroUsize,
}
