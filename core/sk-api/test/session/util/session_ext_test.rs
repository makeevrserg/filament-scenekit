use crate::session::model::{PreparedSession, Session};
use crate::v1::command::Action;
use crate::v1::{Command, Fire, SetNumber, property};
use sk_core::value::model::Value;
use std::time::Duration;

const MULTI_SLOT_MANIFEST: &str = r#"{
  "bindings": [
    { "id": "progress", "kind": "number", "default": { "value": 0.0 } },
    { "id": "go", "kind": "trigger" }
  ],
  "timelines": [
    {
      "id": "idle_clip",
      "duration": 2.0,
      "loopMode": "loop",
      "keyedObjects": [
        {
          "target": "/materials/mat_0",
          "channels": [
            {
              "property": "roughness",
              "valueKind": "number",
              "keyframes": [
                { "time": 0.0, "value": { "value": 0.25 } },
                { "time": 2.0, "value": { "value": 0.25 } }
              ]
            }
          ]
        }
      ]
    },
    {
      "id": "active_clip",
      "duration": 2.0,
      "loopMode": "loop",
      "keyedObjects": [
        {
          "target": "/materials/mat_0",
          "channels": [
            {
              "property": "roughness",
              "valueKind": "number",
              "keyframes": [
                { "time": 0.0, "value": { "value": 0.75 } },
                { "time": 2.0, "value": { "value": 0.75 } }
              ]
            }
          ]
        }
      ]
    }
  ],
  "scene": {
    "stateMachines": [
      {
        "id": "sm_0",
        "layers": [
          {
            "id": "main",
            "initialStateId": "idle",
            "states": [
              { "id": "idle", "clipRef": "idle_clip" },
              { "id": "active", "clipRef": "active_clip" }
            ],
            "transitions": [
              {
                "id": "t_go",
                "from": "idle",
                "to": "active",
                "when": [
                  { "kind": "fired", "bindingId": "go" }
                ]
              }
            ]
          }
        ]
      }
    ]
  }
}"#;

const MOTION_AND_PROPERTY_MANIFEST: &str = r#"{
  "datablocks": [
    { "uid": "block_0" }
  ],
  "nodes": [
    { "uid": "src_0", "kind": "mesh", "datablock": "block_0" },
    { "uid": "eff_node", "kind": "effector", "effector": "rand_0" },
    { "uid": "gen_node", "kind": "generator", "generator": "cloner_0" }
  ],
  "effectors": [
    {
      "id": "rand_0",
      "params": {
        "type": "random",
        "strength": 1.0,
        "position": [1.0, 0.0, 0.0]
      }
    }
  ],
  "generators": [
    {
      "id": "cloner_0",
      "kind": "cloner",
      "cloner": {
        "sources": ["src_0"],
        "effectors": [
          { "node": "eff_node", "enabled": true }
        ],
        "distribution": {
          "mode": "grid",
          "count": [16, 16, 1],
          "size": [1.0, 1.0, 1.0]
        }
      }
    }
  ],
  "timelines": [
    {
      "id": "grow_clip",
      "duration": 1.0,
      "loopMode": "clamp",
      "keyedObjects": [
        {
          "target": "/materials/mat_0",
          "channels": [
            {
              "property": "roughness",
              "valueKind": "number",
              "keyframes": [
                { "time": 0.0, "value": { "value": 0.2 } },
                { "time": 1.0, "value": { "value": 0.2 } }
              ]
            }
          ]
        },
        {
          "target": "/node/src_0",
          "channels": [
            {
              "property": "scale",
              "valueKind": "vec3",
              "keyframes": [
                { "time": 0.0, "value": { "value": [1.0, 1.0, 1.0] } },
                { "time": 1.0, "value": { "value": [3.0, 3.0, 3.0] } }
              ]
            }
          ]
        }
      ]
    }
  ],
  "scene": {
    "stateMachines": [
      {
        "id": "sm_0",
        "layers": [
          {
            "id": "main",
            "initialStateId": "grow",
            "states": [
              { "id": "grow", "clipRef": "grow_clip" }
            ]
          }
        ]
      }
    ]
  }
}"#;

fn build_command(action: Action) -> Command {
    Command {
        action: Some(action),
    }
}

fn find_layer_state(session: &Session, layer_id: &str) -> Option<String> {
    session
        .scene()
        .collect_layer_states()
        .into_iter()
        .find(|layer| layer.layer == layer_id)
        .map(|layer| layer.state)
}

fn find_first_motion_table_revision(session: &mut Session) -> Option<u64> {
    let published = session.update_frame(false);
    published
        .frame
        .generators
        .first()
        .and_then(|generator| generator.modules.first())
        .and_then(|module| module.motion.as_ref())
        .map(|motion| motion.table_revision)
}

#[test]
fn given_multiple_slots_when_switching_a_b_a_then_preserves_independent_time_bindings_and_state_machine()
 {
    let mut session = Session::load(MULTI_SLOT_MANIFEST).expect("load manifest");
    assert!(session.select_slot("slot-a"));
    assert!(!session.select_slot("slot-a"));

    session
        .apply(build_command(Action::SetNumber(SetNumber {
            id: "progress".into(),
            value: 3.5,
        })))
        .expect("set binding on slot-a");
    session
        .apply(build_command(Action::Fire(Fire { id: "go".into() })))
        .expect("fire trigger on slot-a");
    session.tick(Duration::from_millis(100));
    let time_a = session.scene().time();
    assert!(time_a > Duration::ZERO);
    assert_eq!(
        session.scene().find_binding("progress"),
        Some(Value::Number(3.5))
    );
    assert_eq!(
        find_layer_state(&session, "main").as_deref(),
        Some("active")
    );

    assert!(session.select_slot("slot-b"));
    assert_eq!(session.scene().time(), Duration::ZERO);
    assert_eq!(
        session.scene().find_binding("progress"),
        Some(Value::Number(0.0))
    );
    assert_eq!(find_layer_state(&session, "main").as_deref(), Some("idle"));

    session
        .apply(build_command(Action::SetNumber(SetNumber {
            id: "progress".into(),
            value: 9.0,
        })))
        .expect("set binding on slot-b");
    session.tick(Duration::from_millis(50));
    let time_b = session.scene().time();
    assert!(time_b > Duration::ZERO);
    assert!(time_b < time_a);

    assert!(session.select_slot("slot-a"));
    assert_eq!(session.scene().time(), time_a);
    assert_eq!(
        session.scene().find_binding("progress"),
        Some(Value::Number(3.5))
    );
    assert_eq!(
        find_layer_state(&session, "main").as_deref(),
        Some("active")
    );

    assert!(session.select_slot("slot-b"));
    assert_eq!(session.scene().time(), time_b);
    assert_eq!(
        session.scene().find_binding("progress"),
        Some(Value::Number(9.0))
    );
    assert_eq!(find_layer_state(&session, "main").as_deref(), Some("idle"));
}

#[test]
fn given_previously_ticked_slot_when_switching_back_then_emits_all_properties_and_monotonic_table_revision()
 {
    let prepared = PreparedSession::load(MOTION_AND_PROPERTY_MANIFEST, &[]).expect("load manifest");
    let mut session = prepared.start(&[0]);

    assert!(session.select_slot("slot-a"));
    let rev_a_initial = find_first_motion_table_revision(&mut session).expect("slot-a motion");
    assert!(rev_a_initial > 0);

    session.tick(Duration::from_millis(500));
    let published_a_tick = session.update_frame(false);
    assert!(
        published_a_tick.frame.properties.is_empty(),
        "constant property should not be marked changed on incremental tick"
    );
    let rev_a_ticked = published_a_tick.frame.generators[0].modules[0]
        .motion
        .as_ref()
        .expect("slot-a ticked motion")
        .table_revision;
    assert!(rev_a_ticked > rev_a_initial);

    assert!(session.select_slot("slot-b"));
    let published_b = session.update_frame(false);
    assert_eq!(published_b.frame.properties.len(), 1);
    assert_eq!(
        published_b.frame.properties[0].value,
        Some(property::Value::Number(0.2))
    );
    let rev_b = published_b.frame.generators[0].modules[0]
        .motion
        .as_ref()
        .expect("slot-b motion")
        .table_revision;
    assert!(rev_b > rev_a_ticked);

    assert!(session.select_slot("slot-a"));
    let published_a_restored = session.update_frame(false);
    assert_eq!(published_a_restored.frame.properties.len(), 1);
    assert_eq!(
        published_a_restored.frame.properties[0].value,
        Some(property::Value::Number(0.2))
    );
    let rev_a_restored = published_a_restored.frame.generators[0].modules[0]
        .motion
        .as_ref()
        .expect("slot-a restored motion")
        .table_revision;
    assert!(rev_a_restored > rev_b);
}

#[test]
fn given_inactive_slot_when_dropped_then_frees_slot_without_disturbing_active_slot() {
    let mut session = Session::load(MULTI_SLOT_MANIFEST).expect("load manifest");
    assert!(session.select_slot("slot-a"));
    session
        .apply(build_command(Action::SetNumber(SetNumber {
            id: "progress".into(),
            value: 4.0,
        })))
        .expect("set slot-a");
    session.tick(Duration::from_millis(100));

    assert!(session.select_slot("slot-b"));
    session
        .apply(build_command(Action::SetNumber(SetNumber {
            id: "progress".into(),
            value: 7.0,
        })))
        .expect("set slot-b");
    session.tick(Duration::from_millis(50));
    let time_b = session.scene().time();

    assert!(!session.drop_slot("slot-a"));
    assert!(!session.drop_slot("missing-slot"));
    assert_eq!(session.scene().time(), time_b);
    assert_eq!(
        session.scene().find_binding("progress"),
        Some(Value::Number(7.0))
    );

    assert!(session.select_slot("slot-a"));
    assert_eq!(session.scene().time(), Duration::ZERO);
    assert_eq!(
        session.scene().find_binding("progress"),
        Some(Value::Number(0.0))
    );
}

#[test]
fn given_active_slot_when_dropped_then_resets_active_slot_to_pristine_initial_state() {
    let mut session = Session::load(MULTI_SLOT_MANIFEST).expect("load manifest");
    assert!(session.select_slot("slot-a"));
    session
        .apply(build_command(Action::SetNumber(SetNumber {
            id: "progress".into(),
            value: 8.0,
        })))
        .expect("set slot-a");
    session
        .apply(build_command(Action::Fire(Fire { id: "go".into() })))
        .expect("fire slot-a");
    session.tick(Duration::from_millis(100));
    assert_eq!(
        find_layer_state(&session, "main").as_deref(),
        Some("active")
    );

    assert!(session.drop_slot("slot-a"));
    assert_eq!(session.scene().time(), Duration::ZERO);
    assert_eq!(
        session.scene().find_binding("progress"),
        Some(Value::Number(0.0))
    );
    assert_eq!(find_layer_state(&session, "main").as_deref(), Some("idle"));

    let published = session.update_frame(false);
    assert!(published.changed);
    assert_eq!(published.frame.properties.len(), 1);
    assert_eq!(
        published.frame.properties[0].value,
        Some(property::Value::Number(0.25))
    );
}
