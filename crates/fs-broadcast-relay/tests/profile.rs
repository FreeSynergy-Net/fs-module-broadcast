//! The defaults of the relay are data, and a profile can only tighten a floor.

use std::time::Duration;

use fs_broadcast_relay::{Limits, ProfileError, RelayProfile};

const TIGHT: &str = include_str!("../data/relay-profile.toml");

#[test]
fn the_shipped_profile_gives_the_numbers_of_the_legacy_relay() {
    let l = Limits::default();
    assert_eq!(l.max_chunk, 16 * 1024 * 1024);
    assert_eq!(l.max_message, 16 * 1024 * 1024);
    assert_eq!(l.handshake_timeout, Duration::from_secs(10));
    assert_eq!(l.idle_timeout, Duration::from_secs(30));
    assert_eq!(l.write_stall, Duration::from_secs(60));
    assert_eq!(l.connect_timeout, Duration::from_secs(10));
    assert_eq!(l.answer_timeout, Duration::from_secs(10));
    assert_eq!((l.max_amf, l.max_connections), (8 * 1024, 64));
    assert_eq!(l.publish_deadline, Duration::from_secs(10));
    assert_eq!(l.recorder_finish, Duration::from_secs(10));
    assert_eq!(l.pre_auth_bytes, 64 * 1024);
}

#[test]
fn a_profile_may_tighten_every_limit() {
    let p = TIGHT
        .replace("max_connections = 64", "max_connections = 8")
        .replace("idle_timeout_secs = 30", "idle_timeout_secs = 5");
    let l = RelayProfile::from_toml(&p).unwrap().limits();
    assert_eq!(
        (l.max_connections, l.idle_timeout),
        (8, Duration::from_secs(5))
    );
}

#[test]
fn a_profile_may_never_weaken_a_limit() {
    for (from, to, name) in [
        (
            "max_connections = 64",
            "max_connections = 65",
            "max_connections",
        ),
        ("max_chunk = 16777216", "max_chunk = 16777217", "max_chunk"),
        ("max_amf = 8192", "max_amf = 8193", "max_amf"),
        (
            "write_stall_secs = 60",
            "write_stall_secs = 61",
            "write_stall_secs",
        ),
        (
            "idle_timeout_secs = 30",
            "idle_timeout_secs = 31",
            "idle_timeout_secs",
        ),
        (
            "pre_auth_bytes = 65536",
            "pre_auth_bytes = 262145",
            "pre_auth_bytes",
        ),
    ] {
        let p = TIGHT.replace(from, to);
        assert_eq!(
            RelayProfile::from_toml(&p).unwrap_err(),
            ProfileError::WeakerThanFloor(name),
            "{to}"
        );
    }
}

#[test]
fn zero_and_unknown_values_are_refused() {
    let zero = TIGHT.replace("max_connections = 64", "max_connections = 0");
    assert_eq!(
        RelayProfile::from_toml(&zero).unwrap_err(),
        ProfileError::Nonsense("max_connections")
    );
    let unknown = format!("{TIGHT}\n[extra]\nx = 1\n");
    assert_eq!(
        RelayProfile::from_toml(&unknown).unwrap_err(),
        ProfileError::Unreadable
    );
}

#[test]
fn the_queue_bounds_have_a_ceiling_a_profile_may_only_lower() {
    let lower = TIGHT.replace("queue_bytes = 8388608", "queue_bytes = 1048576");
    assert!(RelayProfile::from_toml(&lower).is_ok());
    for (from, to, name) in [
        (
            "queue_bytes = 8388608",
            "queue_bytes = 8388609",
            "queue_bytes",
        ),
        (
            "record_queue_bytes = 67108864",
            "record_queue_bytes = 67108865",
            "record_queue_bytes",
        ),
    ] {
        assert_eq!(
            RelayProfile::from_toml(&TIGHT.replace(from, to)).unwrap_err(),
            ProfileError::WeakerThanFloor(name),
            "{to}"
        );
    }
}

#[test]
fn the_shipped_profile_has_no_front_and_a_profile_may_name_one() {
    assert!(RelayProfile::standard().front().is_none());
    let with = format!("{TIGHT}\n[front]\nhost = \"stream.example.org\"\nport = 1936\n");
    let front = RelayProfile::from_toml(&with)
        .unwrap()
        .front()
        .expect("a front");
    assert_eq!(
        front,
        fs_broadcast_relay::Front::new("stream.example.org", 1936).unwrap()
    );
}

#[test]
fn a_front_with_a_scheme_a_path_a_blank_or_no_port_is_refused() {
    for host in [
        "rtmps://x.example.org",
        "x.example.org/live",
        "x .example.org",
        "",
        "-x.example.org",
        "x.example.org:1936",
    ] {
        let p = format!("{TIGHT}\n[front]\nhost = \"{host}\"\nport = 1936\n");
        assert_eq!(
            RelayProfile::from_toml(&p).unwrap_err(),
            ProfileError::Nonsense("front"),
            "{host:?}"
        );
    }
    let zero = format!("{TIGHT}\n[front]\nhost = \"x.example.org\"\nport = 0\n");
    assert_eq!(
        RelayProfile::from_toml(&zero).unwrap_err(),
        ProfileError::Nonsense("front")
    );
    assert!(fs_broadcast_relay::Front::new("::1", 1936).is_ok());
}
