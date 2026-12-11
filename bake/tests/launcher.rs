// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

// Runs the built task binary, rather than calling `main()` in the test
// process, whose arguments are the test harness's own.
#[test]
fn lists_shared_and_project_tasks() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_bake-agent-context-tasks"))
        .arg("--list")
        .output()
        .unwrap();
    assert!(output.status.success());
    let tasks = String::from_utf8(output.stdout).unwrap();
    for task in ["agent:context:install", "test:coverage"] {
        assert!(tasks.contains(task), "{task}: {tasks}");
    }
}
