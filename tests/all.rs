mod charts_and_combo_test;
mod context_and_lifecycle_test;
mod interaction_runtime_test;
mod marks_test;
mod primitives_test;

#[test]
fn scaffold_smoke() {
    assert!(!chartoxus::chartcore::VERSION.is_empty());
}
