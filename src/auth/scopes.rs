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
}

impl std::str::FromStr for Scope {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "org:read" => Ok(Scope::OrgRead),
            "org:write" => Ok(Scope::OrgWrite),
            "org:admin" => Ok(Scope::OrgAdmin),
            "project:read" => Ok(Scope::ProjectRead),
            "project:write" => Ok(Scope::ProjectWrite),
            "project:admin" => Ok(Scope::ProjectAdmin),
            "team:read" => Ok(Scope::TeamRead),
            "team:write" => Ok(Scope::TeamWrite),
            "team:admin" => Ok(Scope::TeamAdmin),
            "event:read" => Ok(Scope::EventRead),
            "event:write" => Ok(Scope::EventWrite),
            "event:admin" => Ok(Scope::EventAdmin),
            "member:read" => Ok(Scope::MemberRead),
            "member:write" => Ok(Scope::MemberWrite),
            "member:admin" => Ok(Scope::MemberAdmin),
            "user:read" => Ok(Scope::UserRead),
            "user:write" => Ok(Scope::UserWrite),
            "user:admin" => Ok(Scope::UserAdmin),
            _ => Err(()),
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
