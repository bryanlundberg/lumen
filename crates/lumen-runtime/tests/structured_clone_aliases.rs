use lumen_runtime::{Completion, Runtime};

#[test]
fn structured_clone_preserves_date_and_regexp_aliases() {
    let result = Runtime::new()
        .eval(
            r#"
            const date = new Date(42);
            const pattern = /a/i;
            pattern.lastIndex = 4;
            const copy = structuredClone({ date, pattern, aliases: [date, pattern] });
            if (copy.date === date || copy.date !== copy.aliases[0] || copy.date.getTime() !== 42)
                throw Error("wrong Date clone");
            if (copy.pattern === pattern || copy.pattern !== copy.aliases[1] ||
                copy.pattern.source !== "a" || copy.pattern.flags !== "i" ||
                copy.pattern.lastIndex !== 0)
                throw Error("wrong RegExp clone");
            "#,
        )
        .unwrap();
    if let Completion::Throw { name, message } = result {
        panic!("{name}: {message}");
    }
}
