use lumen_runtime::{Completion, Runtime};

#[test]
fn custom_event_defaults_undefined_detail_to_null() {
    let result = Runtime::new()
        .eval(
            r#"
            for (const [detail, expected] of [[undefined, null], [null, null], [false, false], [0, 0]]) {
                if (new CustomEvent("event", { detail }).detail !== expected)
                    throw Error("wrong CustomEvent.detail");
            }
            if (new CustomEvent("event").detail !== null) throw Error("wrong default");
            "#,
        )
        .unwrap();
    if let Completion::Throw { name, message } = result {
        panic!("{name}: {message}");
    }
}
