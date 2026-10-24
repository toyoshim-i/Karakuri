//! Shared test fixtures providing dummy procedural shaders across all six layer kinds.

use karakuri_store::hash::Hash;
use karakuri_store::store::Store;

use super::{save, Node, Saving};

pub const L1: &str = r#"
proc test_l1 {
  kind L1
  topology points
  capacity [128, 4096] = 512
  emit position
  element {
    position = vec3(0.0, 0.0, 0.0);
  }
}
"#;

pub const L2: &str = r#"
proc test_l2 {
  kind L2
  consumes position
  deform {
    position = position + vec3(1.0, 0.0, 0.0);
  }
}
"#;

pub const L3: &str = r#"
proc test_l3 {
  kind L3
  camera {
    eye = vec3(0.0, 2.0, 9.0);
    target = vec3(0.0, 0.0, 0.0);
  }
}
"#;

pub const FIELD: &str = r#"
proc test_field {
  kind Field
  field {
    distance = sd_sphere(point, 1.0);
  }
}
"#;

pub const L4: &str = r#"
proc test_l4 {
  kind L4
  blend additive
  consumes position
  vertex {
    clip = camera * vec4(position, 1.0);
    point_rate = 0.016;
  }
  fragment {
    color = vec4(1.0, 1.0, 1.0, 1.0);
  }
}
"#;

pub const L5: &str = r#"
proc test_l5 {
  kind L5
  param scanline : float [0.0, 1.0] = 0.5
  frame {
    let s = tap(src, point_coord);
    color = vec4(s.xyz * scanline, s.w);
  }
}
"#;

/// Save a test set named `all_six` containing all six layer kinds (`L1`, `L2`, `L3`, `Field`, `L4`, `L5`)
/// and a `scanline = 0.8` parameter on `L5`.
pub fn save_all_six(store: &Store, capacity: u32) {
    let sources = [
        (karakuri_ir::Kind::L1, L1, "test_l1"),
        (karakuri_ir::Kind::L2, L2, "test_l2"),
        (karakuri_ir::Kind::L3, L3, "test_l3"),
        (karakuri_ir::Kind::Field, FIELD, "test_field"),
        (karakuri_ir::Kind::L4, L4, "test_l4"),
        (karakuri_ir::Kind::L5, L5, "test_l5"),
    ];

    let nodes: Vec<Node> = sources
        .iter()
        .map(|(kind, src, name)| {
            let hash = Hash::of(src.as_bytes());
            store.put_artifact(src.as_bytes()).expect("store artifact");
            Node {
                hash,
                layer: *kind,
                index: 0,
                name: Some((*name).to_string()),
            }
        })
        .collect();

    let params = vec![karakuri_engine::ParamWrite::at(
        karakuri_ir::Kind::L5,
        0,
        "scanline",
        0.8,
    )];

    save(
        store,
        crate::Asked::Operator,
        "all_six",
        Saving {
            nodes: &nodes,
            capacities: &[capacity],
            params: &params,
            bindings: &[],
            edges: &[],
            camera: &karakuri_engine::camera::Orbit::default(),
            layering: karakuri_engine::set::Layering::Overdraw,
            live: None,
            seeds: &[1],
        },
    )
    .expect("save all_six set");
}
