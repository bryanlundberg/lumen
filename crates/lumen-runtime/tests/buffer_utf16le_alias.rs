use lumen_runtime::{Completion, Runtime};

#[test]
fn buffer_accepts_the_hyphenated_utf16le_alias() {
    let result = Runtime::new()
        .eval(
            r#"
            if (!Buffer.isEncoding("UTF-16LE") ||
                Buffer.from("A", "UTF-16LE").toString("hex") !== "4100" ||
                Buffer.from([65, 0]).toString("utf-16le") !== "A" ||
                Buffer.byteLength("A", "utf-16le") !== 2)
                throw Error("inconsistent UTF-16LE alias");
            "#,
        )
        .unwrap();
    if let Completion::Throw { name, message } = result {
        panic!("{name}: {message}");
    }
}
