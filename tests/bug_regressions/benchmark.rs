use std::process::Command;

#[test]
fn smoke_policy_handles_empty_and_terminal_menus() {
    use rustmage::{Action, Player, Target, policy};
    let mut game = crate::support::scenario(Player::P0);
    assert_eq!(policy::smoke_index(&game, &[]), 0);
    let menu = game.legal_actions();
    assert!(!menu.is_empty());
    let stale_target = Action::ChooseTarget {
        target: Target::Player(Player::P1),
    };
    assert_eq!(policy::smoke_index(&game, &[stale_target, Action::Keep]), 1);
    game.apply(Player::P0, Action::Concede).unwrap();
    assert_eq!(policy::smoke_index(&game, &menu), menu.len());
    let view = game.observe(Player::P0);
    assert_eq!(
        policy::smoke_index_from_observation(&view, &menu),
        menu.len()
    );
}

fn invalid_input(args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_benchmark"))
        .args(args)
        .output()
        .unwrap();
    let error = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{error}");
    assert!(output.stdout.is_empty());
    error.into_owned()
}

#[test]
fn rejects_invalid_game_counts_and_archives() {
    for count in ["0", "many"] {
        let error = invalid_input(&[count]);
        assert!(error.contains("game count"), "{error}");
    }
    assert!(invalid_input(&["--standard-smoke", "0"]).contains("game count"));
    let error = invalid_input(&["1", "data/decks/afr-set-only.json"]);
    assert!(error.contains("afr-set-only.json"), "{error}");
}

fn invalid_deck(games: &str, archive: &str, matchup: &str) {
    let error = invalid_input(&[games, archive]);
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
