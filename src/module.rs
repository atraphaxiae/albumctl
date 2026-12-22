// SPDX-FileCopyrightText: Copyright (C) Nile Jocson <atraphaxiae@gmail.com>
// SPDX-License-Identifier: MPL-2.0

use std::{
	collections::{BTreeMap, HashMap},
	path::PathBuf,
};

use serde::{Deserialize, Serialize};

use crate::{replaygain::Replaygain, source::Source, transcode::Transcode};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RootModule {
	#[serde(default)]
	pub tools: Tools,
	pub presets: HashMap<String, Preset>,

	#[serde(default)]
	pub metadata: Metadata,
	pub contents: RootContents,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RootContents {
	pub modules: Vec<PathBuf>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Module {
	#[serde(default)]
	pub metadata: Metadata,

	#[serde(rename = "discs")]
	pub tracklist: Option<Tracklist>,
	pub contents: Contents,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tools {
	pub ffmpeg: Option<PathBuf>,
	pub rsgain: Option<PathBuf>,
	pub sacd_extract: Option<PathBuf>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Preset {
	pub transcode: Option<Transcode>,
	pub replaygain: Option<Replaygain>,
}

pub type Metadata = BTreeMap<String, Value>;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Value {
	Single(String),
	List(Vec<String>),
}

pub type Tracklist = Vec<Disc>;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Disc {
	#[serde(default)]
	pub metadata: Metadata,

	#[serde(default)]
	pub tracks: Vec<Track>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Track {
	#[serde(default)]
	pub metadata: Metadata,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Contents {
	Modules(Vec<PathBuf>),
	Sources(Vec<Source>),
}
