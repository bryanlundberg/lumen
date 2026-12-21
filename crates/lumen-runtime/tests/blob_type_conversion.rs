use lumen_runtime::{Completion, Runtime};

#[test]
fn blob_converts_falsy_types_before_normalizing() {
    let result = Runtime::new()
        .eval(
            r#"
            for (const [type, expected] of [
                [false, "false"], [0, "0"], [null, "null"], [undefined, ""],
                ["TEXT/PLAIN", "text/plain"], ["a\nb", ""]
            ]) {
                const actual = new Blob([], { type }).type;
                if (actual !== expected) throw Error(JSON.stringify([type, actual, expected]));
            }
            "#,
        )
        .unwrap();
    if let Completion::Throw { name, message } = result {
        panic!("{name}: {message}");
    }
}
