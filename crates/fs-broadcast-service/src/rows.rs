//! A stream as a record of the form `rows` or `single-record`.
//!
//! Pattern: Adapter (Projection) - the stream of the port as a `RecordView` by the field names of `catalog/forms.json`; the module
//! delivers the values as text. A target is one read-only `target` value (`name url state`), in the order they were added. A key is
//! never a value: only `key-set` says that one is kept.

use fs_broadcast_module::{Revision, Secret, Stream, StreamState, Target, TargetState};
use fs_kernel_interfaces::module::{RecordView, Value};

use crate::forms::{
    COMMAND_DELETE, COMMAND_RENAME, COMMAND_ROTATE_KEY, COMMAND_STOP, COMMAND_TARGET_ADD,
};
use crate::revision::token_of;

fn value(path: &str, text: &str) -> Value {
    Value::new(path, text)
}

const fn state_word(state: StreamState) -> &'static str {
    match state {
        StreamState::Idle => "idle",
        StreamState::Checking => "checking",
        StreamState::Live => "live",
        StreamState::Ended => "ended",
        StreamState::Error => "error",
        StreamState::Interrupted => "interrupted",
    }
}

const fn target_word(state: TargetState) -> &'static str {
    match state {
        TargetState::Off => "off",
        TargetState::Waiting => "waiting",
        TargetState::Connecting => "connecting",
        TargetState::Sending => "sending",
        TargetState::Retrying => "retrying",
        TargetState::Refused => "refused",
    }
}

fn shell(stream: &Stream, revision: Revision, mut values: Vec<Value>) -> RecordView {
    let mut view = RecordView::default();
    stream.id.to_string().clone_into(&mut view.id);
    values.insert(0, value("name", &stream.name));
    values.insert(1, value("state", state_word(stream.state)));
    view.values = values;
    view.revision = token_of(revision);
    view.may = vec![
        COMMAND_RENAME.to_owned(),
        COMMAND_STOP.to_owned(),
        COMMAND_ROTATE_KEY.to_owned(),
        COMMAND_DELETE.to_owned(),
        COMMAND_TARGET_ADD.to_owned(),
    ];
    view
}

/// The line of a stream in the list: name and state.
#[must_use]
pub(crate) fn row(stream: &Stream, revision: Revision) -> RecordView {
    shell(stream, revision, vec![])
}

/// The whole stream: name, state, the address senders connect to (no key), whether it records, and one `target` value per target.
#[must_use]
pub(crate) fn whole(
    stream: &Stream,
    revision: Revision,
    targets: &[Target],
    key: Option<&Secret>,
) -> RecordView {
    let mut values = vec![
        value("ingest", &stream.ingest_url),
        value("recording", if stream.recording { "yes" } else { "no" }),
    ];
    // The publisher key of a stream made or rotated a moment ago, handed over once (see `one_time.rs`); never again.
    if let Some(key) = key {
        values.push(value("publisher-key", key.expose()));
    }
    for t in targets {
        values.push(value(
            "target",
            &format!(
                "{} {} {} {}",
                t.name,
                t.url,
                target_word(t.state),
                if t.has_key { "key-set" } else { "no-key" }
            ),
        ));
    }
    shell(stream, revision, values)
}
