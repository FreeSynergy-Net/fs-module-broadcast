//! The default profile is data, and a profile can only tighten a floor.

use fs_broadcast_module::{Profile, ProfileError};

#[test]
fn the_shipped_profile_is_valid_and_keeps_the_legacy_numbers() {
    let p = Profile::standard();
    assert_eq!(p.grace().as_secs(), 30);
    assert_eq!(p.page().get(), 100);
}

#[test]
fn a_profile_may_tighten() {
    let p = Profile::from_toml("grace_secs = 5\npage_size = 10\n").unwrap();
    assert_eq!((p.grace().as_secs(), p.page().get()), (5, 10));
}

#[test]
fn a_profile_may_never_weaken_a_floor() {
    assert_eq!(
        Profile::from_toml("grace_secs = 31\npage_size = 10\n"),
        Err(ProfileError::WeakerThanFloor("grace_secs"))
    );
    assert_eq!(
        Profile::from_toml("grace_secs = 5\npage_size = 101\n"),
        Err(ProfileError::WeakerThanFloor("page_size"))
    );
    assert_eq!(
        Profile::from_toml("grace_secs = 0\npage_size = 10\n"),
        Err(ProfileError::Zero("grace_secs"))
    );
    assert_eq!(
        Profile::from_toml("grace_secs = 5\npage_size = 10\nextra = 1\n"),
        Err(ProfileError::Unreadable)
    );
}
