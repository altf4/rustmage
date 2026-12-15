use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

macro_rules! companion {
    ($condition:expr) => {
        &CardRules {
            effect: Effect::Creature(2, 1),
            extras: &CardExtras {
                companion: Some($condition),
                ..CardExtras::EMPTY
            },
            ..CardRules::EMPTY
        }
    };
}

fn card(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn config(player: Player, deck: Vec<Card>, rules: DeckRules) -> Config {
    Config {
        decks: [deck.clone(), deck],
        seed: 127,
        starting_player: player,
        deck_rules: rules,
    }
}

fn choice(index: u16) -> Action {
    Action::ChooseCompanion { index: Some(index) }
}

const DECLINE: Action = Action::ChooseCompanion { index: None };

fn can_reveal(rule: &'static CardRules, test: &[Card]) -> bool {
    let candidate = card("Spectral Sailor");
    let _fixture = fixture_rules::activate(&[(candidate, rule)]);
    let mut deck = test.to_vec();
    deck.resize(7.max(deck.len()), Card::Forest);
    let game = Game::new_with_companions(
        config(Player::P0, deck, DeckRules::Freeform),
        OutsideGameConfig {
            mode: OutsideGameMode::CasualCollection,
            pools: [vec![candidate, Card::Shock], vec![]],
        },
    )
    .unwrap();
    game.legal_actions().contains(&choice(0))
}

#[test]
fn physical_starting_deck_checks_faces_symbols_names_and_activated_abilities() {
    use CompanionCondition::*;
    const ALLOWED: &[&str] = &["Cat", "Elemental", "Nightmare", "Dinosaur", "Beast"];
    let even = companion!(EvenManaValues);
    assert!(can_reveal(
        even,
        &[Card::GrizzlyBears, card("Cease // Desist")]
    ));
    // Rooms combine both mana values during deck construction.
    let ten = card("Mirror Room // Fractured Realm");
    let seven = card("Central Elevator // Promising Stairs");
    assert_eq!((ten.fixed_mana_value(), seven.fixed_mana_value()), (10, 7));
    assert!(can_reveal(even, &[ten]));
    assert!(!can_reveal(even, &[seven]));
    let symbols = companion!(UniqueManaSymbols);
    assert!(can_reveal(
        symbols,
        &[card("Mosswood Dreadknight"), card("Lightning Helix")]
    ));
    for card in [
        Card::Counterspell,
        card("Another Round"),
        card("Cease // Desist"),
        card("Eclipsed Elf"),
    ] {
        assert!(!can_reveal(symbols, &[card]), "{}", card.name());
    }
    let tribes = companion!(CreatureSubtypes(ALLOWED));
    assert!(can_reveal(
        tribes,
        &[
            card("Barkform Harvester"),
            card("Savannah Lions"),
            Card::Shock
        ]
    ));
    assert!(!can_reveal(tribes, &[Card::GrizzlyBears]));
    let high = companion!(MinimumNonlandManaValue(3));
    assert!(can_reveal(high, &[Card::Divination, Card::HillGiant]));
    assert!(!can_reveal(high, &[card("Tangled Florahedron")]));
    let low = companion!(MaximumPermanentManaValue(2));
    assert!(can_reveal(
        low,
        &[
            Card::Divination,
            Card::GrizzlyBears,
            card("Marketback Walker")
        ]
    ));
    assert!(!can_reveal(low, &[Card::HillGiant]));
    let unique = companion!(UniqueNonlandNames);
    assert!(can_reveal(
        unique,
        &[Card::Shock, Card::Forest, Card::Forest]
    ));
    assert!(!can_reveal(unique, &[Card::Shock, Card::Shock]));
    let odd = companion!(OddNonlandManaValues);
    assert!(can_reveal(odd, &[seven, Card::Shock]));
    assert!(!can_reveal(odd, &[ten]));
    assert!(!can_reveal(odd, &[Card::GrizzlyBears]));
    let common = companion!(SharedNonlandType);
    assert!(can_reveal(
        common,
        &[
            card("Barkform Harvester"),
            card("Fear of Abduction"),
            Card::GrizzlyBears
        ]
    ));
    assert!(!can_reveal(
        common,
        &[card("Cease // Desist"), Card::Shock, Card::Divination]
    ));
    assert!(!can_reveal(
        common,
        &[
            card("Barkform Harvester"),
            card("Fear of Abduction"),
            card("Glimmerlight")
        ]
    ));
    let activated = companion!(ActivatedPermanents);
    assert!(can_reveal(
        activated,
        &[
            Card::Forest,
            Card::LlanowarElves,
            card("Bedhead Beastie"),
            Card::Divination
        ]
    ));
    assert!(!can_reveal(activated, &[Card::GrizzlyBears]));
}

#[test]
fn companion_size_uses_format_minimum_and_ignores_sideboards() {
    let candidate = card("Spectral Sailor");
    let _fixture = fixture_rules::activate(&[(
        candidate,
        companion!(CompanionCondition::MinimumExtraCards(20)),
    )]);
    let player = Player::P1;
    for (rules, mode, minimum) in [
        (
            DeckRules::Constructed,
            OutsideGameMode::ConstructedSideboard,
            60,
        ),
        (DeckRules::Freeform, OutsideGameMode::LimitedSideboard, 40),
        (DeckRules::Freeform, OutsideGameMode::CasualCollection, 7),
    ] {
        for extra in [19, 20] {
            let mut game = Game::new_with_companions(
                config(player, vec![Card::Forest; minimum + extra], rules),
                OutsideGameConfig {
                    mode,
                    pools: [vec![], vec![candidate, Card::Island]],
                },
            )
            .unwrap();
            assert_eq!(
                game.legal_actions().contains(&choice(0)),
                extra == 20,
                "{mode:?}"
            );
            if extra == 19 {
                reject(&mut game, choice(0));
            }
        }
    }
    let outside = OutsideGameConfig {
        mode: OutsideGameMode::LimitedSideboard,
        pools: [vec![], vec![candidate]],
    };
    assert!(matches!(
        Game::new_with_companions(
            config(player, vec![Card::Forest; 39], DeckRules::Freeform),
            outside,
        ),
        Err(Error::InvalidDeck(_))
    ));
}

fn both(owner: Player, candidate: Card) -> Game {
    let mut pools = [vec![candidate], vec![candidate]];
    pools[owner.index()] = vec![Card::Shock, candidate, candidate];
    Game::new_with_companions(
        config(owner, vec![Card::Forest; 60], DeckRules::Constructed),
        OutsideGameConfig {
            mode: OutsideGameMode::ConstructedSideboard,
            pools,
        },
    )
    .unwrap()
}

fn indexed(game: &mut Game, action: Action) {
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &action)
        .unwrap();
    game.apply_index(game.actor().unwrap(), game.revision(), index)
        .unwrap();
}

#[test]
fn both_seats_choose_privately_before_hands_then_the_reveals_are_public() {
    let candidate = card("Spectral Sailor");
    let _fixture =
        fixture_rules::activate(&[(candidate, companion!(CompanionCondition::EvenManaValues))]);
    for owner in [Player::P0, Player::P1] {
        let mut root = both(owner, candidate);
        let other = owner.other();
        let public = root.observe(other);
        assert_eq!(public.actor, Some(owner));
        assert_eq!(public.decision, "companion");
        assert!(public.actions.is_empty());
        assert!(public.companions.is_none());
        assert!(public.owned_outside.unwrap()[owner.index()].is_none());
        assert!(
            public
                .players
                .iter()
                .all(|p| p.hand_count == 0 && p.library_count == 60)
        );
        reject(&mut root, choice(0));
        reject(&mut root, choice(3));
        let checkpoint = root.snapshot();
        let mut raw = root.clone();
        let mut independent = root.clone();
        drop(root);
        act(&mut raw, choice(2));
        indexed(&mut independent, choice(2));
        assert_eq!(raw.snapshot(), independent.snapshot());
        assert_eq!(raw.actor(), Some(other));
        let before_hand = raw.observe(other);
        assert_eq!(
            before_hand.known_outside.unwrap()[owner.index()],
            [candidate]
        );
        assert!(before_hand.players.iter().all(|p| p.hand_count == 0));
        reject(&mut raw, choice(2));
        act(&mut raw, choice(0));
        act(&mut independent, DECLINE);
        assert!(independent.observe(owner).companions.unwrap()[other.index()].is_none());
        for viewer in [owner, other] {
            let view = raw.observe(viewer);
            assert!(
                view.companions
                    .unwrap()
                    .into_iter()
                    .all(|slot| slot.unwrap().card == candidate)
            );
            assert_eq!(view.decision, "mulligan");
            assert_eq!(view.actor, Some(owner));
            assert!(view.players.iter().all(|p| p.hand_count == 7));
            assert!(
                view.objects
                    .iter()
                    .all(|object| object.zone != Zone::Hand || object.owner == viewer)
            );
        }
        independent.restore(&checkpoint).unwrap();
        for action in [choice(2), choice(0)] {
            let json = serde_json::to_string(&action).unwrap();
            indexed(&mut independent, serde_json::from_str(&json).unwrap());
        }
        assert_eq!(raw.snapshot(), independent.snapshot());
        act(&mut raw, Action::Mulligan);
        assert!(!raw.legal_actions().contains(&choice(0)));
    }
}

fn declared(player: Player, candidate: Card) -> Game {
    let mut setup = both(player, candidate);
    act(&mut setup, choice(2));
    act(&mut setup, DECLINE);
    let mut game = scenario(player);
    game.state.outside_game = setup.state.outside_game;
    game
}

#[test]
fn companion_payment_uses_mana_abilities_and_never_puts_an_ability_on_the_stack() {
    let candidate = card("Spectral Sailor");
    let _fixture =
        fixture_rules::activate(&[(candidate, companion!(CompanionCondition::EvenManaValues))]);
    let p = Player::P1;
    let mut game = declared(p, candidate);
    game.state.step = Step::Upkeep;
    reject(&mut game, Action::BeginCompanion);
    game.state.step = Step::Main1;
    game.state.active = p.other();
    reject(&mut game, Action::BeginCompanion);
    game.state.active = p;
    let spell = put(&mut game, p, "Divination", Zone::Hand);
    cast(&mut game, spell, None);
    reject(&mut game, Action::BeginCompanion);
    settle(&mut game);
    game.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
    reject(&mut game, Action::BeginCompanion);
    let forest = spawn(&mut game, p, Card::Forest, Zone::Battlefield);
    let root = game.snapshot();
    act(&mut game, Action::BeginCompanion);
    assert_eq!(game.observe(p).decision, "companion_payment");
    reject(
        &mut game,
        Action::PayCompanion {
            payment: [0, 0, 0, 0, 0, 2],
        },
    );
    act(&mut game, Action::TapMana { card: forest });
    let pending = game.snapshot();
    let mut cancelled = game.clone();
    let mut replay = game.clone();
    act(&mut cancelled, Action::AbortCompanion);
    act(&mut cancelled, Action::ChooseManaRollback { keep: false });
    assert_eq!(cancelled.snapshot(), root);
    let payment = Action::PayCompanion {
        payment: [0, 0, 0, 0, 1, 2],
    };
    indexed(&mut replay, payment.clone());
    act(&mut game, payment.clone());
    assert_eq!(game.snapshot(), replay.snapshot());
    assert!(game.state.stack.is_empty());
    assert_eq!(game.state.pending, Pending::Priority);
    assert_eq!(game.actor(), Some(p));
    assert_eq!(game.state.players[p.index()].spells_cast_this_turn, 1);
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    for viewer in [p, p.other()] {
        let view = game.observe(viewer);
        assert_eq!(
            view.companions.unwrap()[p.index()],
            Some(CompanionView {
                card: candidate,
                outside: false,
                action_taken: true
            })
        );
        assert!(
            view.objects
                .iter()
                .any(|o| o.owner == p && o.zone == Zone::Hand && o.card == candidate)
        );
        assert_eq!(view.sideboard_counts.unwrap()[p.index()], 2);
    }
    replay.restore(&pending).unwrap();
    act(&mut replay, payment);
    assert_eq!(game.snapshot(), replay.snapshot());
    game.state.players[p.index()].mana = [8; 6];
    reject(&mut game, Action::BeginCompanion);
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(p.other()));
}

#[test]
fn another_outside_effect_cannot_transfer_the_special_action_to_an_identical_copy() {
    let candidate = card("Spectral Sailor");
    let _fixture =
        fixture_rules::activate(&[(candidate, companion!(CompanionCondition::EvenManaValues))]);
    let p = Player::P0;
    let mut game = declared(p, candidate);
    game.admit_revealed_outside_to_library(p, 0);
    assert!(game.legal_actions().contains(&Action::BeginCompanion));
    let mut took_other = game.clone();
    took_other.admit_revealed_outside_to_library(p, 0);
    assert!(took_other.legal_actions().contains(&Action::BeginCompanion));
    game.admit_revealed_outside_to_library(p, 1);
    reject(&mut game, Action::BeginCompanion);
    assert_eq!(
        game.observe(p.other()).companions.unwrap()[p.index()],
        Some(CompanionView {
            card: candidate,
            outside: false,
            action_taken: false
        })
    );
}
