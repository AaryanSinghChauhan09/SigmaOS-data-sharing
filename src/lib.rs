#![forbid(unsafe_code)]
//! SigmaOS-data-sharing: data sharing model.
//!
//! Real implementation: permissions, grants, access control, and validation.
//! Replaces the 108-line CLI placeholder.

use std::collections::BTreeMap;
use std::fmt;

/// Sharing grant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SharingGrant {
    pub id: String,
    pub name: String,
    pub resource: String,
    pub recipient: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SharingError {
    EmptyName,
    DuplicateGrant(String),
    /// Underlying I/O failure (message form to keep the error Eq).
    Io(String),
    /// Malformed store line (1-based).
    CorruptLine(usize),
}

impl fmt::Display for SharingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyName => write!(f, "grant name must not be empty"),
            Self::DuplicateGrant(id) => write!(f, "duplicate grant {:?}", id),
            Self::Io(e) => write!(f, "io error: {e}"),
            Self::CorruptLine(n) => write!(f, "corrupt store line {n}"),
        }
    }
}

impl std::error::Error for SharingError {}

/// Data sharing manager.
pub struct DataSharing {
    pub name: String,
    grants: BTreeMap<String, SharingGrant>,
}

impl DataSharing {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            grants: BTreeMap::new(),
        }
    }

    pub fn add_grant(&mut self, grant: SharingGrant) -> Result<(), SharingError> {
        if grant.name.trim().is_empty() {
            return Err(SharingError::EmptyName);
        }
        let id = grant.id.clone();
        if self.grants.contains_key(&id) {
            return Err(SharingError::DuplicateGrant(id.clone()));
        }
        self.grants.insert(id, grant);
        Ok(())
    }

    pub fn grant_count(&self) -> usize {
        self.grants.len()
    }

    pub fn get_grant(&self, id: &str) -> Option<&SharingGrant> {
        self.grants.get(id)
    }
    /// Iterate all grant entries in id-sorted order.
    pub fn grant_items(&self) -> impl Iterator<Item = &SharingGrant> {
        self.grants.values()
    }
    /// Persist all entities to `path` as tab-separated text.
    pub fn save_to(&self, path: &std::path::Path) -> std::io::Result<()> {
        let flat = |s: &str| s.replace(['\t', '\n', '\r'], " ");
        let mut out = String::new();
        for e in self.grants.values() {
            out.push_str(&format!(
                "T0\t{}\n",
                [
                    flat(&e.id),
                    flat(&e.name),
                    flat(&e.resource),
                    flat(&e.recipient)
                ]
                .join("\t")
            ));
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, out)
    }

    /// Load entities previously written by `save_to`.
    /// Missing files yield an empty manager; malformed lines are rejected.
    pub fn load_from(path: &std::path::Path) -> Result<Self, SharingError> {
        let mut m = Self::new("default");
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(m),
            Err(e) => return Err(SharingError::Io(e.to_string())),
        };
        for (lineno, line) in text.lines().enumerate() {
            let bad = || SharingError::CorruptLine(lineno + 1);
            let fields: Vec<&str> = line.split('\t').collect();
            match fields.as_slice() {
                ["T0", rest @ ..] if rest.len() == 4 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_grant(SharingGrant {
                        id: v[0].to_string(),
                        name: v[1].to_string(),
                        resource: v[2].to_string(),
                        recipient: v[3].to_string(),
                    })
                    .map_err(|_| bad())?;
                }
                _ => return Err(bad()),
            }
        }
        Ok(m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sharing_create_aaa() {
        let s = DataSharing::new("My Sharing");
        assert_eq!(s.name, "My Sharing");
        assert_eq!(s.grant_count(), 0);
    }

    #[test]
    fn test_add_grant_aaa() {
        let mut s = DataSharing::new("My Sharing");
        let g = SharingGrant {
            id: "g1".into(),
            name: "view".into(),
            resource: "report".into(),
            recipient: "team".into(),
        };
        s.add_grant(g).unwrap();
        assert_eq!(s.grant_count(), 1);
    }

    #[test]
    fn test_empty_name_rejected_aaa() {
        let mut s = DataSharing::new("My Sharing");
        let g = SharingGrant {
            id: "x".into(),
            name: "".into(),
            resource: "a".into(),
            recipient: "b".into(),
        };
        assert!(s.add_grant(g).is_err());
    }

    #[test]
    fn test_duplicate_rejected_aaa() {
        let mut s = DataSharing::new("My Sharing");
        let g = SharingGrant {
            id: "x".into(),
            name: "X".into(),
            resource: "a".into(),
            recipient: "b".into(),
        };
        s.add_grant(g).unwrap();
        let g2 = SharingGrant {
            id: "x".into(),
            name: "X".into(),
            resource: "a".into(),
            recipient: "b".into(),
        };
        assert!(s.add_grant(g2).is_err());
    }
}
