use lumen_runtime::{Completion, Runtime};

#[test]
fn querystring_stringify_leaves_unsupported_values_empty() {
    let result = Runtime::new()
        .eval(
            r#"
            const querystring = require("node:querystring");
            const values = {
                obj: { x: 1 }, a: [1, undefined, false, null, Infinity, ["nested"]],
                n: -Infinity, b: 2n, c: NaN, s: "a b", z: 0
            };
            const actual = querystring.stringify(values);
            const expected = "obj=&a=1&a=&a=false&a=&a=&a=&n=&b=2&c=&s=a%20b&z=0";
            if (actual !== expected) throw Error(actual);
            "#,
        )
        .unwrap();
    if let Completion::Throw { name, message } = result {
        panic!("{name}: {message}");
    }
}
