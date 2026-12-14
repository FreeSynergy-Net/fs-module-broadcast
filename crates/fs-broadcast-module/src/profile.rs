//! `Profile`: the named numbers of the module, as data.
//!
//! Pattern: Parameter Object (data with a default) - the default ships as `data/profile.toml` and is read by code; a profile given by
//! the composition root replaces it, but only by tightening: the floors below stay in code and no profile may weaken them
//! (CLAUDE.md 7a.10 and 7a.11). Nothing picks its own profile.

use std::time::Duration;

use serde::Deserialize;

/// The shipped default.
const STANDARD: &str = include_str!("../data/profile.toml");

/// The longest grace any profile may name (stricter = shorter).
const GRACE_FLOOR_SECS: u64 = 30;
/// The largest page any profile may name (stricter = smaller).
const PAGE_FLOOR: usize = 100;

/// Why a profile is not accepted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ProfileError {
    /// The text is not a profile (the cause is not quoted).
    #[error("the profile could not be read")]
    Unreadable,
    /// A value is zero.
    #[error("the profile names a zero for {0}")]
    Zero(&'static str),
    /// A value is weaker than the floor of the code.
    #[error("the profile is weaker than the floor for {0}")]
    WeakerThanFloor(&'static str),
}

/// How many streams a page of the list holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageSize(usize);

impl PageSize {
    /// The number of streams on a page.
    pub const fn get(self) -> usize {
        self.0
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Raw {
    grace_secs: u64,
    page_size: usize,
}

/// The numbers of the module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Profile {
    grace: Duration,
    page: PageSize,
}

impl Profile {
    /// The shipped default profile.
    ///
    /// # Panics
    /// Never for a build that passes its tests: the shipped file is checked by them.
    pub fn standard() -> Self {
        Self::from_toml(STANDARD).expect("the shipped profile is valid")
    }

    /// A profile from TOML text; refused if a value is zero or weaker than a floor.
    pub fn from_toml(text: &str) -> Result<Self, ProfileError> {
        let raw: Raw = toml::from_str(text).map_err(|_| ProfileError::Unreadable)?;
        if raw.grace_secs == 0 {
            return Err(ProfileError::Zero("grace_secs"));
        }
        if raw.page_size == 0 {
            return Err(ProfileError::Zero("page_size"));
        }
        if raw.grace_secs > GRACE_FLOOR_SECS {
            return Err(ProfileError::WeakerThanFloor("grace_secs"));
        }
        if raw.page_size > PAGE_FLOOR {
            return Err(ProfileError::WeakerThanFloor("page_size"));
        }
        Ok(Self {
            grace: Duration::from_secs(raw.grace_secs),
            page: PageSize(raw.page_size),
        })
    }

    /// How long targets stay connected and the recording stays open after the sender dropped.
    pub const fn grace(&self) -> Duration {
        self.grace
    }

    /// The size of a page of the list.
    pub const fn page(&self) -> PageSize {
        self.page
    }
}
