use sigmaos_false::run;
use pretty_assertions::assert_eq;

#[test]
fn always_fails() {
    assert_eq!(run(&[]), 1);
    assert_eq!(run(&["anything".into()]), 1);
}
