//! Printed companion conditions at the public pregame boundary.
use super::*;

pub(super) const GYRUDA: &str = "Gyruda, Doom of Depths";
pub(super) const JEGANTHA: &str = "Jegantha, the Wellspring";
pub(super) const KAHEERA: &str = "Kaheera, the Orphanguard";
pub(super) const KERUGA: &str = "Keruga, the Macrosage";
pub(super) const LURRUS: &str = "Lurrus of the Dream-Den";
pub(super) const LUTRI: &str = "Lutri, the Spellchaser";
pub(super) const OBOSH: &str = "Obosh, the Preypiercer";
pub(super) const UMORI: &str = "Umori, the Collector";
pub(super) const YORION: &str = "Yorion, Sky Nomad";
pub(super) const ZIRDA: &str = "Zirda, the Dawnwaker";

const COMPANIONS: [(&str, [usize; 2], u32); 10] = [
    (GYRUDA, [1, 2], 4),
    (JEGANTHA, [3, 4], 4),
    (KAHEERA, [4, 0], 1),
    (KERUGA, [4, 1], 3),
    (LURRUS, [0, 2], 1),
    (LUTRI, [1, 3], 1),
    (OBOSH, [2, 3], 3),
    (UMORI, [2, 4], 2),
    (YORION, [0, 1], 3),
    (ZIRDA, [3, 0], 1),
];

fn card(name: &str) -> Card {
    Card::from_name(name).unwrap_or_else(|| panic!("unknown card {name}"))
}

fn opening(candidate: &str, cards: &[&str], size: usize) -> Game {
    let mut deck = cards.iter().map(|name| card(name)).collect::<Vec<_>>();
    deck.resize(size, Card::Forest);
    Game::new_with_companions(
        Config {
            decks: [deck, vec![Card::Island; 60]],
            starting_player: P,
            seed: 3882,
            deck_rules: DeckRules::Constructed,
        },
        OutsideGameConfig {
            mode: OutsideGameMode::ConstructedSideboard,
            pools: [vec![card("Plains"), card(candidate)], vec![]],
        },
    )
    .unwrap()
}
const SELECT: Action = Action::ChooseCompanion { index: Some(1) };
const DECLINE: Action = Action::ChooseCompanion { index: None };

#[test]
fn all_ten_can_be_cast_normally_with_each_hybrid_payment_and_no_pregame_designation() {
    for (name, colors, generic) in COMPANIONS {
        let mut ordinary = vec![
            card(name),
            card("Aegis Turtle"),
            card("Aegis Turtle"),
            card("Fiend Artisan"),
            card("Crystalline Giant"),
            card("Heartless Act"),
        ];
        ordinary.resize(60, Card::Swamp);
        let g = Game::new(Config {
            decks: [ordinary, vec![Card::Island; 60]],
            starting_player: P,
            seed: 77,
            deck_rules: DeckRules::Constructed,
        })
        .unwrap();
        assert_eq!(g.observe(P).decision, "mulligan");
        assert!(g.observe(P).companions.is_none());
        check_hybrid(name, colors, if name == JEGANTHA { 1 } else { 2 }, generic);
    }
}

#[test]
fn each_reveal_restriction_uses_the_actual_starting_deck_excluding_outside_cards() {
    let pairs: [(&str, &[&str], &[&str]); 9] = [
        (
            GYRUDA,
            &["Heartless Act", "Fiend Artisan"],
            &["Aegis Turtle"],
        ),
        (
            JEGANTHA,
            &["Heartless Act", "Springjaw Trap"],
            &["Fiend Artisan"],
        ),
        (
            KAHEERA,
            &["Fiend Artisan", "Heartless Act", KERUGA],
            &["Aegis Turtle"],
        ),
        (
            KERUGA,
            &["Crystalline Giant", "Indatha Triome"],
            &["Heartless Act"],
        ),
        (
            LURRUS,
            &["Fiend Artisan", "Barrier Breach"],
            &["Crystalline Giant"],
        ),
        (
            LUTRI,
            &["Indatha Triome", "Indatha Triome", "Aegis Turtle"],
            &["Aegis Turtle", "Aegis Turtle"],
        ),
        (
            OBOSH,
            &["Aegis Turtle", "Crystalline Giant"],
            &["Fiend Artisan"],
        ),
        (
            UMORI,
            &["Crystalline Giant", "Indatha Crystal"],
            &["Crystalline Giant", "Indatha Crystal", "Aegis Turtle"],
        ),
        (
            ZIRDA,
            &[
                "Indatha Triome",
                "Indatha Crystal",
                "Fiend Artisan",
                "Heartless Act",
            ],
            &["Aegis Turtle"],
        ),
    ];
    for (name, yes, no) in pairs {
        let valid = opening(name, yes, 60);
        assert!(valid.legal_actions().contains(&SELECT), "{name}");
        let mut invalid = opening(name, no, 60);
        reject(&mut invalid, SELECT);
        assert!(invalid.legal_actions().contains(&DECLINE));
    }
    reject(&mut opening(YORION, &[], 79), SELECT);
    assert!(opening(YORION, &[], 80).legal_actions().contains(&SELECT));
}

#[test]
fn each_declaration_is_private_until_reveal_then_payable_once_without_using_the_stack() {
    for (name, _, _) in COMPANIONS {
        let mut g = opening(name, &[], if name == YORION { 80 } else { 60 });
        let hidden = g.observe(Q);
        assert!(hidden.actions.is_empty() && hidden.companions.is_none());
        assert!(hidden.owned_outside.is_none());
        assert_eq!(
            g.observe(P).owned_outside.unwrap()[0].as_deref(),
            Some(&[card("Plains"), card(name)][..])
        );
        assert_eq!(hidden.players[0].hand_count, 0);
        reject(&mut g, Action::ChooseCompanion { index: Some(0) });
        let mut no = g.clone();
        act(&mut no, DECLINE);
        act(&mut no, DECLINE);
        assert!(no.observe(Q).companions.is_none());
        branch(&mut g, SELECT);
        assert_eq!(g.observe(Q).known_outside.unwrap()[0], [card(name)]);
        act(&mut g, DECLINE);
        assert_eq!(g.observe(P).players[0].hand_count, 7);
        act(&mut g, Action::Keep);
        act(&mut g, Action::Keep);
        act(&mut g, Action::FinishOpeningHand);
        act(&mut g, Action::FinishOpeningHand);
        for _ in 0..8 {
            if g.state.step == Step::Main1 {
                break;
            }
            reject(&mut g, Action::BeginCompanion);
            act(&mut g, Action::Pass);
        }
        assert_eq!(g.state.step, Step::Main1);
        g.state.players[0].mana = [0, 0, 0, 0, 0, 2];
        reject(&mut g, Action::BeginCompanion);
        g.state.players[0].mana[5] = 3;
        branch(&mut g, Action::BeginCompanion);
        reject(
            &mut g,
            Action::PayCompanion {
                payment: [0, 0, 0, 0, 0, 2],
            },
        );
        branch(
            &mut g,
            Action::PayCompanion {
                payment: [0, 0, 0, 0, 0, 3],
            },
        );
        assert_eq!(g.state.players[0].mana, [0; 6]);
        assert!(g.state.stack.is_empty());
        assert_eq!(g.state.players[0].spells_cast_this_turn, 0);
        for viewer in [P, Q] {
            let view = g.observe(viewer);
            assert_eq!(view.sideboard_counts.unwrap()[0], 1);
            assert_eq!(view.players[0].hand_count, 8);
            assert_eq!(
                view.companions.unwrap()[0],
                Some(CompanionView {
                    card: card(name),
                    outside: false,
                    action_taken: true
                })
            );
            assert!(
                view.objects
                    .iter()
                    .any(|o| o.owner == P && o.zone == Zone::Hand && o.card == card(name))
            );
        }
        g.state.players[0].mana[5] = 3;
        reject(&mut g, Action::BeginCompanion);
    }
}
