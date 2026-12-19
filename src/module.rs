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
	pub metadata: BTreeMap<String, Value>,

	#[serde(default)]
	pub tracklist: Vec<Disc>,
	pub contents: Contents,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Module {
	#[serde(default)]
	pub metadata: BTreeMap<String, Value>,

	#[serde(default)]
	pub tracklist: Vec<Disc>,
	pub contents: Contents,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tools {
	pub ffmpeg_path: Option<PathBuf>,
	pub rsgain_path: Option<PathBuf>,
	pub sacd_extract_path: Option<PathBuf>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Preset {
	pub transcode: Option<Transcode>,
	pub replaygain: Option<Replaygain>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Value {
	Single(String),
	List(Vec<String>),
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Disc {
	#[serde(default)]
	pub metadata: BTreeMap<String, Value>,

	#[serde(default)]
	pub tracks: Vec<Track>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Track {
	#[serde(default)]
	pub metadata: BTreeMap<String, Value>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Contents {
	Modules(Vec<PathBuf>),
	Sources(Vec<Source>),
}
