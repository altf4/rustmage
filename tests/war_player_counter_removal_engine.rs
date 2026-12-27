//! Bounded counter-removal decisions distinguish player counters from permanent counters.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{
        authored::{CardRules, one},
        *,
    },
    engine::*,
};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const OPPONENT: Action = Action::ChooseTarget {
    target: Target::Player(Q),
};
const REMOVE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::Object {
                zone: TargetZone::Battlefield,
                relation: 0,
                kinds: 1 | 16 | PLANESWALKER_KIND as u8,
                nonland: false,
                other: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            TargetRule::Player {
                opponent_only: true,
            },
        ])),
        &[Instruction::RemoveUpToTargetCounters(5)],
    ),
    ..CardRules::EMPTY
};

const BEFORE: PlayerCounters = PlayerCounters {
    poison: 2,
    energy: 5,
    experience: 3,
    rad: 2,
    ticket: 1,
};

fn begin(game: &mut Game) -> CardId {
    let spell = put(game, P, "Shock", Zone::Hand);
    act(game, Action::AnnounceCast { card: spell });
    spell
}

fn resolve_choice(game: &mut Game, action: Action) {
    act(game, action);
    pay(game);
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn select(counter: PlayerCounterKind) -> Action {
    Action::SelectTargetPlayerCounter { counter }
}

#[test]
fn mixed_player_counters_are_bounded_and_staged_with_exact_raw_and_index_results() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &REMOVE)]);
    let mut game = scenario(P);
    for kind in PlayerCounterKind::ALL {
        game.state.players[Q.index()].add_player_counter(kind, BEFORE.get(kind));
    }
    game.state.players[P.index()].add_player_counter(PlayerCounterKind::Energy, 7);
    begin(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    resolve_choice(&mut game, OPPONENT);

    let domain = game.player_counter_removal_domain().unwrap();
    assert_eq!(
        (domain.recipient, domain.available, domain.maximum),
        (Q, BEFORE, 5)
    );
    assert_eq!(
        game.legal_action_space().player_counter_removal,
        Some(domain)
    );
    assert!(game.counter_removal_domain().is_none());
    assert!(game.observe(Q).target_player_counter_removal.is_none());

    let checkpoint = game.snapshot();
    let mut declined = game.clone();
    act(&mut declined, Action::FinishTargetCounterRemoval);
    assert_eq!(declined.state.players[Q.index()].player_counters(), BEFORE);

    let mut indexed = game.clone();
    for counter in PlayerCounterKind::ALL {
        let action = select(counter);
        let index = indexed
            .legal_actions()
            .iter()
            .position(|a| *a == action)
            .unwrap();
        indexed.apply_index(P, indexed.revision(), index).unwrap();
        assert_eq!(indexed.state.players[Q.index()].player_counters(), BEFORE);
    }
    assert_eq!(
        indexed
            .observe(P)
            .target_player_counter_removal
            .unwrap()
            .selected
            .total(),
        5
    );
    assert!(indexed.observe(Q).target_player_counter_removal.is_none());
    reject(&mut indexed, select(PlayerCounterKind::Energy));
    let finish = indexed
        .legal_actions()
        .iter()
        .position(|a| *a == Action::FinishTargetCounterRemoval)
        .unwrap();
    indexed.apply_index(P, indexed.revision(), finish).unwrap();

    act(&mut game, select(PlayerCounterKind::Energy));
    act(&mut game, select(PlayerCounterKind::Energy));
    let remove = Action::ChoosePlayerCounterRemoval {
        counters: PlayerCounters {
            poison: 1,
            energy: 1,
            experience: 1,
            rad: 1,
            ticket: 1,
        },
    };
    reject(
        &mut game,
        Action::ChoosePlayerCounterRemoval {
            counters: PlayerCounters {
                poison: 3,
                ..PlayerCounters::default()
            },
        },
    );
    reject(
        &mut game,
        Action::ChoosePlayerCounterRemoval {
            counters: PlayerCounters {
                energy: 5,
                ticket: 1,
                ..PlayerCounters::default()
            },
        },
    );
    reject(
        &mut game,
        Action::SelectTargetCounter {
            counter: CounterKind::Charge,
        },
    );
    assert_eq!(
        serde_json::from_str::<Action>(&serde_json::to_string(&remove).unwrap()).unwrap(),
        remove
    );
    act(&mut game, remove.clone());
    assert_eq!(indexed.snapshot(), game.snapshot());
    assert_eq!(
        game.state.players[Q.index()].player_counters(),
        PlayerCounters {
            poison: 1,
            energy: 4,
            experience: 2,
            rad: 1,
            ticket: 0,
        }
    );
    assert_eq!(
        game.state.players[P.index()].player_counter(PlayerCounterKind::Energy),
        7
    );
    indexed.restore(&checkpoint).unwrap();
    act(&mut indexed, remove);
    assert_eq!(indexed.snapshot(), game.snapshot());
}

#[test]
fn a_counterless_opponent_is_still_a_legal_target() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &REMOVE)]);
    let mut game = scenario(P);
    let spell = begin(&mut game);
    resolve_choice(&mut game, OPPONENT);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    assert!(game.player_counter_removal_domain().is_none());
    reject(&mut game, Action::FinishTargetCounterRemoval);
}

#[test]
fn the_same_instruction_keeps_exact_owned_permanent_counter_removal() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &REMOVE)]);
    let mut game = scenario(P);
    let artifact = put(&mut game, P, "Short Bow", Zone::Battlefield);
    let unfitting = put(&mut game, Q, "Forest", Zone::Battlefield);
    game.add_counter(artifact, CounterKind::Charge, 4);
    game.add_counter(artifact, CounterKind::Shield, 2);
    begin(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(unfitting),
        },
    );
    resolve_choice(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(artifact),
        },
    );
    assert_eq!(
        game.counter_removal_domain().unwrap().recipient,
        game.object_ref(artifact)
    );
    assert!(game.player_counter_removal_domain().is_none());
    assert!(game.observe(P).target_player_counter_removal.is_none());
    reject(&mut game, select(PlayerCounterKind::Energy));
    let mut counters = Counters::of(CounterKind::Charge, 3);
    counters.add(CounterKind::Shield, 2);
    act(&mut game, Action::ChooseCounterRemoval { counters });
    assert_eq!(game.counter_count(artifact, CounterKind::Charge), 1);
    assert_eq!(game.counter_count(artifact, CounterKind::Shield), 0);
}
