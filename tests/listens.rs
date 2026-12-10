//! `Manager::listens` says exactly when `Manager::fire` starts a trigger: the glue skips the whole firing (and the
//! building of the event's data) for a hook nobody listens to.

use mod_skript::horizon_skript_core::host::Recorder;
use mod_skript::horizon_skript_core::run::Event;
use mod_skript::horizon_skript_core::value::Value;
use mod_skript::horizon_skript_core::{Manager, Registry};
use std::path::PathBuf;

const ALICE: u128 = 1;

fn manager(scripts: &[(&str, &str, bool)]) -> (Manager, Recorder) {
    let mut m = Manager::new(Registry::new(), PathBuf::new());
    let host = Recorder::with_players(&[(ALICE, "Alice")]);
    for (key, text, enabled) in scripts {
        m.load_source(&host, key, text, *enabled)
            .expect("the script parses");
    }
    (m, host)
}

fn alice() -> Event {
    Event {
        player: Some(Value::Player {
            uuid: ALICE,
            name: "Alice".to_owned(),
        }),
        ..Event::default()
    }
}

/// What firing `event` made the host do.
fn fired(m: &mut Manager, host: &Recorder, event: &str) -> usize {
    let before = host.sent.borrow().len();
    m.fire(host, event, alice());
    host.sent.borrow().len() - before
}

#[test]
fn listens_exactly_where_firing_starts_a_trigger() {
    let (mut m, host) = manager(&[
        (
            "a.sk",
            "on join:\n\tsend \"hi\" to player\n\non quit:\n\tsend \"bye\" to player\n",
            true,
        ),
        ("b.sk", "on join:\n\tsend \"again\" to player\n", true),
        (
            "off.sk",
            "on arm swing:\n\tsend \"swing\" to player\n",
            false,
        ),
    ]);
    for event in ["join", "quit", "arm swing", "break", "chat", "death", ""] {
        let listens = m.listens(event);
        let started = fired(&mut m, &host, event);
        assert_eq!(
            listens,
            started > 0,
            "event {event:?}: listens {listens}, the firing sent {started}"
        );
    }
    assert!(m.listens("join") && m.listens("quit"));
    assert!(!m.listens("arm swing"), "a disabled script does not listen");
    assert!(!m.listens("break"));
}

#[test]
fn an_empty_manager_listens_to_nothing_and_a_command_trigger_is_no_event() {
    let (m, _) = manager(&[]);
    assert!(!m.listens("join"));
    let (m, _) = manager(&[(
        "c.sk",
        "command /hello:\n\ttrigger:\n\t\tsend \"x\" to player\n",
        true,
    )]);
    assert!(!m.listens("hello") && !m.listens("join"));
}
