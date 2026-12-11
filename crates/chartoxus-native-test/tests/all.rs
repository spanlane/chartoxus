mod blitz_svg_test;

#[test]
fn blitz_harness_compiles() {
    let _ = std::any::type_name::<blitz_dom::BaseDocument>();
}
