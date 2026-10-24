use std::path::{Path, PathBuf};
use std::process::Command;

use karakuri_environment::setfile;
use karakuri_store::store::Store;

fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("workspace root")
}

fn run(args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_karakuri-cli"))
        .current_dir(workspace())
        .args(args)
        .output()
        .expect("run karakuri-cli");
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    (out.status.success(), stderr)
}

mod gpu {
    use super::*;

    #[test]
    fn cli_load_set_with_and_without_watch_includes_all_six_layers_and_l5_params() {
        let dir = tempfile::tempdir().expect("tempdir");
        let store_path = dir.path().join("store");
        let store = Store::open(&store_path).expect("store");

        setfile::test_fixtures::save_all_six(&store, 512);

        let store_str = store_path.to_str().unwrap();
        let out_no_watch = dir.path().join("out_no_watch.png");
        let out_no_watch_str = out_no_watch.to_str().unwrap();

        let (ok, stderr_no_watch) = run(&[
            "--store",
            store_str,
            "--load-set",
            "all_six",
            "--render",
            out_no_watch_str,
            "--frames",
            "2",
        ]);
        let expected_nodes =
            "nodes: test_l1, test_l2, test_l3, orbit, test_l4, test_field, test_l5";
        let expected_scratch = [
            "A0-test_l1.kir",
            "A1-test_l2.kir",
            "A2-test_l3.kir",
            "A3-test_l4.kir",
            "A4-test_field.kir",
            "A5-test_l5.kir",
        ];
        assert!(ok, "run without --watch failed:\n{stderr_no_watch}");
        assert!(
            !stderr_no_watch.contains("no parameter named `scanline`"),
            "stderr without --watch rejected scanline parameter:\n{stderr_no_watch}"
        );
        assert!(
            stderr_no_watch.contains(expected_nodes),
            "stderr without --watch must list all six nodes in canonical order:\n{stderr_no_watch}"
        );
        for pair in expected_scratch.windows(2) {
            let (first, second) = (pair[0], pair[1]);
            let pos1 = stderr_no_watch.find(first).expect(first);
            let pos2 = stderr_no_watch.find(second).expect(second);
            assert!(
                pos1 < pos2,
                "without --watch: {first} must precede {second}:\n{stderr_no_watch}"
            );
        }

        let out_watch = dir.path().join("out_watch.png");
        let out_watch_str = out_watch.to_str().unwrap();

        let (ok, stderr_watch) = run(&[
            "--store",
            store_str,
            "--load-set",
            "all_six",
            "--watch",
            "--render",
            out_watch_str,
            "--frames",
            "2",
        ]);
        assert!(ok, "run with --watch failed:\n{stderr_watch}");
        assert!(
            !stderr_watch.contains("no parameter named `scanline`"),
            "stderr with --watch rejected scanline parameter:\n{stderr_watch}"
        );
        assert!(
            stderr_watch.contains(expected_nodes),
            "stderr with --watch must list all six nodes in the exact same order as without --watch:\n{stderr_watch}"
        );
        assert!(
            stderr_watch.contains(&format!("slot 0: {}", expected_scratch.join(" + "))),
            "stderr with --watch must materialise scratch files in canonical node order:\n{stderr_watch}"
        );
    }
}
