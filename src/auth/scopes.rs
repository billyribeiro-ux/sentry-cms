use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Scope {
    // Organization scopes
    OrgRead,
    OrgWrite,
    OrgAdmin,

    // Project scopes
    ProjectRead,
    ProjectWrite,
    ProjectAdmin,

    // Team scopes
    TeamRead,
    TeamWrite,
    TeamAdmin,

    // Event scopes
    EventRead,
    EventWrite,
    EventAdmin,

    // Member scopes
    MemberRead,
    MemberWrite,
    MemberAdmin,

    // User scopes
    UserRead,
    UserWrite,
    UserAdmin,
}

impl Scope {
    pub fn as_str(&self) -> &'static str {
        match self {
            Scope::OrgRead => "org:read",
            Scope::OrgWrite => "org:write",
            Scope::OrgAdmin => "org:admin",
            Scope::ProjectRead => "project:read",
            Scope::ProjectWrite => "project:write",
            Scope::ProjectAdmin => "project:admin",
            Scope::TeamRead => "team:read",
            Scope::TeamWrite => "team:write",
            Scope::TeamAdmin => "team:admin",
            Scope::EventRead => "event:read",
            Scope::EventWrite => "event:write",
            Scope::EventAdmin => "event:admin",
            Scope::MemberRead => "member:read",
            Scope::MemberWrite => "member:write",
            Scope::MemberAdmin => "member:admin",
            Scope::UserRead => "user:read",
            Scope::UserWrite => "user:write",
            Scope::UserAdmin => "user:admin",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "org:read" => Some(Scope::OrgRead),
            "org:write" => Some(Scope::OrgWrite),
            "org:admin" => Some(Scope::OrgAdmin),
            "project:read" => Some(Scope::ProjectRead),
            "project:write" => Some(Scope::ProjectWrite),
            "project:admin" => Some(Scope::ProjectAdmin),
            "team:read" => Some(Scope::TeamRead),
            "team:write" => Some(Scope::TeamWrite),
            "team:admin" => Some(Scope::TeamAdmin),
            "event:read" => Some(Scope::EventRead),
            "event:write" => Some(Scope::EventWrite),
            "event:admin" => Some(Scope::EventAdmin),
            "member:read" => Some(Scope::MemberRead),
            "member:write" => Some(Scope::MemberWrite),
            "member:admin" => Some(Scope::MemberAdmin),
            "user:read" => Some(Scope::UserRead),
            "user:write" => Some(Scope::UserWrite),
            "user:admin" => Some(Scope::UserAdmin),
            _ => None,
        }
    }
}

/// Convert scopes to bitfield for storage
pub fn scopes_to_bits(scopes: &[Scope]) -> i32 {
    scopes
        .iter()
        .map(|s| 1 << (*s as u8))
        .fold(0, |acc, bit| acc | bit)
}

/// Convert bitfield back to scopes
pub fn bits_to_scopes(bits: i32) -> Vec<Scope> {
    let all_scopes = [
        Scope::OrgRead,
        Scope::OrgWrite,
        Scope::OrgAdmin,
        Scope::ProjectRead,
        Scope::ProjectWrite,
        Scope::ProjectAdmin,
        Scope::TeamRead,
        Scope::TeamWrite,
        Scope::TeamAdmin,
        Scope::EventRead,
        Scope::EventWrite,
        Scope::EventAdmin,
        Scope::MemberRead,
        Scope::MemberWrite,
        Scope::MemberAdmin,
        Scope::UserRead,
        Scope::UserWrite,
        Scope::UserAdmin,
    ];

    all_scopes
        .iter()
        .filter(|s| (bits & (1 << (**s as u8))) != 0)
        .copied()
        .collect()
}

/// Check if required scopes are present
pub fn has_scopes(have: &[Scope], required: &[Scope]) -> bool {
    let have_set: HashSet<_> = have.iter().copied().collect();
    required.iter().all(|s| have_set.contains(s))
}
