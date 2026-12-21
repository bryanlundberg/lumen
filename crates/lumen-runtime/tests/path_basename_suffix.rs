use lumen_runtime::{Completion, Runtime};

#[test]
fn posix_basename_removes_a_suffix_matching_the_entire_path() {
    let result = Runtime::new()
        .eval(
            r#"
            const { basename } = require("node:path").posix;
            for (const [path, suffix, expected] of [
                ["a", "a", ""], ["x/a", "x/a", ""], ["x/a", "a", "a"],
                ["a/", "a", "a"], ["file.txt", ".txt", "file"]
            ]) {
                const actual = basename(path, suffix);
                if (actual !== expected) throw Error(JSON.stringify([path, suffix, actual, expected]));
            }
            "#,
        )
        .unwrap();
    if let Completion::Throw { name, message } = result {
        panic!("{name}: {message}");
    }
}
