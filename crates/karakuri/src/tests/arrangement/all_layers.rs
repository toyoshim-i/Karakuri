use super::*;
use karakuri_environment::setfile;

#[test]
fn a_load_with_all_six_layers_includes_l5_and_its_parameters() {
    let root = std::env::temp_dir().join(format!(
        "karakuri-all-layers-load-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let _ = std::fs::remove_dir_all(&root);
    let store = Store::open(&root).expect("store");

    setfile::test_fixtures::save_all_six(&store, 128);

    let (tx, rx) = std::sync::mpsc::channel();
    let mut aiming = Aiming::new(
        tx,
        watch::Aim {
            head: karakuri_environment::compile::Named::bare("dummy.kir"),
            rest: Vec::new(),
            layering: Layering::Overdraw,
            live: None,
            capacity: None,
            seed_salt: 0,
            salts: Vec::new(),
            camera: karakuri_engine::camera::Orbit::default(),
            overrides: Vec::new(),
            published: Vec::new(),
            bindings: Vec::new(),
            edges: Vec::new(),
            authorities: Vec::new(),
            set: None,
        },
        karakuri_mcp::Slots::unpointed(),
        0,
    );

    let _line = loading(&root, 0, 1, &mut aiming, "all_six").expect("loading succeeds");
    let aim = rx.try_recv().expect("aim received");

    assert_eq!(aim.head.name.as_deref(), Some("test_l1"));
    assert_eq!(
        aim.rest.len(),
        5,
        "aim.rest must have exactly 5 remaining layers (L2, L3, L4, Field, L5)"
    );
    let rest_names: Vec<Option<&str>> = aim.rest.iter().map(|n| n.name.as_deref()).collect();
    assert_eq!(
        rest_names,
        vec![
            Some("test_l2"),
            Some("test_l3"),
            Some("test_l4"),
            Some("test_field"),
            Some("test_l5"),
        ],
        "aim.rest must contain all remaining layers in canonical order"
    );
    assert!(
        aim.overrides
            .iter()
            .any(|p| p.key == "scanline" && p.value == 0.8),
        "aim.overrides must contain scanline parameter for L5"
    );

    let _ = std::fs::remove_dir_all(&root);
}
