use std::process::Command;

fn invalid_deck(games: &str, archive: &str, matchup: &str) {
    let output = Command::new(env!("CARGO_BIN_EXE_benchmark"))
        .args([games, archive])
        .output()
        .unwrap();
    let error = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{error}");
    assert!(output.stdout.is_empty());
    assert!(error.contains(matchup), "{error}");
    assert!(error.contains("more than 4 Llanowar Elves"), "{error}");
}

#[test]
fn reports_invalid_initial_deck() {
    invalid_deck(
        "1",
        "tests/data/benchmark_invalid_initial.json",
        "Five Elves vs Five Elves at seed 42",
    );
}

#[test]
fn reports_invalid_rotated_deck() {
    invalid_deck(
        "2",
        "tests/data/benchmark_invalid_rotation.json",
        "All Islands vs Five Elves at seed 1",
    );
}
