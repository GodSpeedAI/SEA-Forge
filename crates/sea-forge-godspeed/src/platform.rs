//! Filesystem metadata inspection used by doctor.
//!
//! Nothing here connects to the socket. A doctor run stats the published inode,
//! reads the configured/effective group, and maps group membership from the
//! local account database. On platforms without Unix sockets the check reports
//! `Unsupported` rather than failing to compile.

use std::collections::BTreeSet;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct GroupFacts {
    pub name: Option<String>,
    pub members: BTreeSet<u32>,
    /// False when the account database could not be read, so membership is
    /// unknown rather than empty. A configured uid is then reported as
    /// *unverified*, never as refused.
    pub members_known: bool,
}

#[derive(Debug, Clone)]
pub struct SocketFacts {
    pub is_socket: bool,
    /// Permission bits (`stat.st_mode & 0o777`).
    pub mode: u32,
    pub owner_uid: u32,
    pub gid: u32,
    pub group: GroupFacts,
}

#[derive(Debug, Clone)]
pub enum SocketState {
    Missing,
    Present(SocketFacts),
    /// `stat` failed for a reason other than absence.
    Unreadable(String),
    Unsupported,
}

#[cfg(unix)]
pub fn inspect_socket(path: &Path) -> SocketState {
    use std::os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt};

    let metadata = match std::fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return SocketState::Missing;
        }
        Err(error) => return SocketState::Unreadable(error.to_string()),
    };
    let mode = metadata.permissions().mode() & 0o777;
    let gid = metadata.gid();
    let group = if mode & 0o060 != 0 {
        group_facts(gid)
    } else {
        GroupFacts {
            name: group_name(gid),
            members: BTreeSet::new(),
            members_known: true,
        }
    };
    SocketState::Present(SocketFacts {
        is_socket: metadata.file_type().is_socket(),
        mode,
        owner_uid: metadata.uid(),
        gid,
        group,
    })
}

#[cfg(not(unix))]
pub fn inspect_socket(_path: &Path) -> SocketState {
    SocketState::Unsupported
}

#[cfg(unix)]
fn group_name(gid: u32) -> Option<String> {
    group_line(gid).map(|(name, _)| name)
}

/// One `/etc/group` record: `name:passwd:gid:member,member`.
#[cfg(unix)]
fn group_line(gid: u32) -> Option<(String, Vec<String>)> {
    let text = std::fs::read_to_string("/etc/group").ok()?;
    for line in text.lines() {
        let mut fields = line.split(':');
        let name = fields.next()?;
        let _password = fields.next()?;
        let id = fields.next()?.parse::<u32>().ok()?;
        if id != gid {
            continue;
        }
        let members = fields
            .next()
            .unwrap_or("")
            .split(',')
            .filter(|member| !member.is_empty())
            .map(str::to_owned)
            .collect();
        return Some((name.to_owned(), members));
    }
    None
}

#[cfg(unix)]
fn group_facts(gid: u32) -> GroupFacts {
    let Some((name, member_names)) = group_line(gid) else {
        return GroupFacts {
            name: None,
            members: BTreeSet::new(),
            members_known: false,
        };
    };
    let Some(passwd) = passwd_entries() else {
        return GroupFacts {
            name: Some(name),
            members: BTreeSet::new(),
            members_known: false,
        };
    };
    let mut members = BTreeSet::new();
    // Named group members.
    for member in member_names {
        if let Some((_, uid, _)) = passwd.iter().find(|(name, _, _)| name == &member) {
            members.insert(*uid);
        }
    }
    // Users whose primary group is this gid.
    for (_, uid, primary_gid) in &passwd {
        if *primary_gid == gid {
            members.insert(*uid);
        }
    }
    GroupFacts {
        name: Some(name),
        members,
        members_known: true,
    }
}

/// `(name, uid, primary_gid)` from `/etc/passwd`.
#[cfg(unix)]
fn passwd_entries() -> Option<Vec<(String, u32, u32)>> {
    let text = std::fs::read_to_string("/etc/passwd").ok()?;
    let mut entries = Vec::new();
    for line in text.lines() {
        let mut fields = line.split(':');
        let name = fields.next()?;
        let _password = fields.next()?;
        let uid = fields.next()?.parse::<u32>().ok()?;
        let gid = fields.next()?.parse::<u32>().ok()?;
        entries.push((name.to_owned(), uid, gid));
    }
    Some(entries)
}
