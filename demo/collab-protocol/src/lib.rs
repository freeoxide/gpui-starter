use std::collections::HashMap;

use serde::{Deserialize, Serialize};

pub type ClientId = u64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Version {
    pub lamport: u64,
    pub origin: ClientId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ShapeKey {
    pub origin: ClientId,
    pub seq: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct WireColor(pub [f32; 4]);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WireStroke {
    pub width: f32,
    pub color: WireColor,
    pub dash: Option<Vec<f32>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WireStyle {
    pub fill: Option<WireColor>,
    pub stroke: Option<WireStroke>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum WireShape {
    Rect {
        bounds: [f32; 4],
        style: WireStyle,
    },
    Ellipse {
        bounds: [f32; 4],
        style: WireStyle,
    },
    Triangle {
        bounds: [f32; 4],
        style: WireStyle,
    },
    Path {
        points: Vec<[f32; 2]>,
        stroke: WireStroke,
    },
    Text {
        position: [f32; 2],
        text: String,
        font_size: f32,
        color: WireColor,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum WireOp {
    Add {
        key: ShapeKey,
        version: Version,
        shape: WireShape,
    },
    Update {
        key: ShapeKey,
        version: Version,
        shape: WireShape,
    },
    Delete {
        key: ShapeKey,
        version: Version,
    },
}

impl WireOp {
    pub fn key(&self) -> ShapeKey {
        match self {
            WireOp::Add { key, .. } | WireOp::Update { key, .. } | WireOp::Delete { key, .. } => {
                *key
            }
        }
    }

    pub fn version(&self) -> Version {
        match self {
            WireOp::Add { version, .. }
            | WireOp::Update { version, .. }
            | WireOp::Delete { version, .. } => *version,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Peer {
    pub id: ClientId,
    pub name: String,
    pub color: WireColor,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CursorMsg {
    pub origin: ClientId,
    pub doc: [f32; 2],
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ShapeEntry {
    pub key: ShapeKey,
    pub version: Version,
    pub shape: WireShape,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SnapshotMsg {
    pub peers: Vec<Peer>,
    pub shapes: Vec<ShapeEntry>,
    #[serde(default)]
    pub tombstones: Vec<(ShapeKey, Version)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct PeerLeaveMsg {
    pub id: ClientId,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    Put(WireShape),
    Remove,
}

#[derive(Clone, Debug, Default)]
pub struct Board {
    shapes: HashMap<ShapeKey, ShapeEntry>,
    tombstones: HashMap<ShapeKey, Version>,
    lamport: u64,
}

impl Board {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn lamport(&self) -> u64 {
        self.lamport
    }

    pub fn next_version(&mut self, origin: ClientId) -> Version {
        self.lamport += 1;
        Version {
            lamport: self.lamport,
            origin,
        }
    }

    pub fn observe(&mut self, version: Version) {
        self.lamport = self.lamport.max(version.lamport) + 1;
    }

    pub fn integrate(&mut self, key: ShapeKey, version: Version, change: Change) -> bool {
        if let Some(entry) = self.shapes.get(&key)
            && version <= entry.version
        {
            return false;
        }
        if self
            .tombstones
            .get(&key)
            .is_some_and(|tombstone| version <= *tombstone)
        {
            return false;
        }
        match change {
            Change::Put(shape) => {
                self.tombstones.remove(&key);
                self.shapes.insert(
                    key,
                    ShapeEntry {
                        key,
                        version,
                        shape,
                    },
                );
            }
            Change::Remove => {
                self.shapes.remove(&key);
                self.tombstones.insert(key, version);
            }
        }
        true
    }

    pub fn shape(&self, key: &ShapeKey) -> Option<&ShapeEntry> {
        self.shapes.get(key)
    }

    pub fn shapes(&self) -> impl Iterator<Item = &ShapeEntry> + '_ {
        self.shapes.values()
    }

    pub fn tombstones(&self) -> impl Iterator<Item = (ShapeKey, Version)> + '_ {
        self.tombstones
            .iter()
            .map(|(key, version)| (*key, *version))
    }

    pub fn replace_all(&mut self, shapes: Vec<ShapeEntry>, tombstones: Vec<(ShapeKey, Version)>) {
        self.shapes.clear();
        self.tombstones.clear();
        for entry in shapes {
            self.lamport = self.lamport.max(entry.version.lamport);
            self.shapes.insert(entry.key, entry);
        }
        for (key, version) in tombstones {
            self.lamport = self.lamport.max(version.lamport);
            self.tombstones.insert(key, version);
        }
    }

    pub fn clear(&mut self) {
        self.shapes.clear();
        self.tombstones.clear();
    }
}

#[cfg(test)]
#[path = "lib.test.rs"]
mod lib_test;
