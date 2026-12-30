//! Targeted source shields and controlled planeswalker entry replacements.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::{
        ability_world::CharacteristicWorld,
        funding::{FundingGoal, FundingState},
        *,
    },
};

use crate::iko;
const P: Player = Player::P0;
const Q: Player = Player::P1;
const WALKER: &str = "Jace, Wielder of Mysteries";
const PROVIDER: &str = "Omen of the Sea";

const SHIELD: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
        &[
            Instruction::GainLife(PlayerSet::Controller, AmountValue::TargetCreaturePower),
            Instruction::PreventNextDamageFromTarget,
        ],
    ),
    ..CardRules::EMPTY
};

fn hit(g: &mut Game, dealer: CardId, preventable: bool, combat: bool, targets: &[Target]) {
    let events = targets
        .iter()
        .map(|&target| DamageEvent {
            source: g.damage_source(dealer),
            target,
            combat,
            preventable,
            amount: 1,
        })
        .collect::<Vec<_>>();
    g.apply_damage_batch(&events);
    g.advance_replacements(true);
}

#[test]
fn target_power_is_live_and_one_event_covers_all_recipients() {
    let _scope = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &SHIELD)]);
    let mut g = scenario(P);
    let dealer = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let other = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, P, "Opt", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(dealer)));
    g.add_counter(dealer, CounterKind::PlusOne, 1);
    iko::branch(&mut g, Action::Pass);
    iko::branch(&mut g, Action::Pass);
    assert_eq!(g.state.players[0].life, 24);
    hit(&mut g, dealer, false, false, &[Target::Player(P)]);
    hit(&mut g, other, true, false, &[Target::Player(P)]);
    assert_eq!(g.state.players[0].life, 22);
    let saved = g.snapshot();
    let recipients = [Target::Player(P), Target::Player(Q), Target::Card(other)];
    for combat in [false, true] {
        g.restore(&saved).unwrap();
        for damage in 0..=1 {
            hit(&mut g, dealer, true, combat, &recipients);
            assert_eq!(g.object_view(other).damage, damage);
            assert_eq!(g.state.players[0].life, 22 - damage);
            assert_eq!(g.state.players[1].life, 20 - damage);
        }
    }
}

#[test]
fn targeted_shield_observes_resolution_identity_cleanup_and_negative_power() {
    const NEGATIVE: CardRules = CardRules {
        effect: Effect::Creature(-1, 4),
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[
        (Card::from_name("Opt").unwrap(), &SHIELD),
        (Card::GrizzlyBears, &NEGATIVE),
    ]);
    let mut g = scenario(P);
    let dealer = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut g, P, "Opt", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(dealer)));
    let blink = |g: &mut Game| {
        g.move_object(dealer, Zone::Exile);
        g.move_object(dealer, Zone::Battlefield);
    };
    let mut illegal = g.clone();
    blink(&mut illegal);
    settle(&mut illegal);
    hit(&mut illegal, dealer, true, false, &[Target::Player(P)]);
    assert_eq!(illegal.state.players[0].life, 19);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 20);
    let mut returned = g.clone();
    blink(&mut returned);
    hit(&mut returned, dealer, true, false, &[Target::Player(P)]);
    assert_eq!(returned.state.players[0].life, 19);
    let mut next = g.clone();
    next.finish_cleanup();
    hit(&mut next, dealer, true, false, &[Target::Player(P)]);
    assert_eq!(next.state.players[0].life, 19);
    hit(&mut g, dealer, true, false, &[Target::Player(P)]);
    assert_eq!(g.state.players[0].life, 20);
}

const LOYALTY: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControlledPlaneswalkerEntryLoyalty],
    }],
    ..CardRules::EMPTY
};
const DOUBLE: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(
            0,
            ReplacementSpec::Counters {
                filter: ReplacementFilter::Permanent,
                kind: Some(CounterKind::Loyalty),
                factor: 2,
                add: 0,
                effects_only: false,
            },
        )],
    }],
    ..CardRules::EMPTY
};

#[test]
fn live_providers_add_to_starting_loyalty_before_doubling_for_the_entry_controller() {
    let _scope = fixture_rules::activate(&[
        (Card::from_name(PROVIDER).unwrap(), &LOYALTY),
        (Card::from_name("Swiftfoot Boots").unwrap(), &DOUBLE),
    ]);
    let mut g = scenario(P);
    put(&mut g, P, PROVIDER, Zone::Battlefield);
    put(&mut g, P, PROVIDER, Zone::Battlefield);
    put(&mut g, P, "Swiftfoot Boots", Zone::Battlefield);
    let same_batch = put(&mut g, P, PROVIDER, Zone::Graveyard);
    let ours = put(&mut g, Q, WALKER, Zone::Graveyard);
    let theirs = put(&mut g, Q, WALKER, Zone::Graveyard);
    let creature = put(&mut g, P, "Hill Giant", Zone::Graveyard);
    let ids = [same_batch, ours, theirs, creature];
    let mut moves = ids.map(|id| g.entry_move(id, Zone::Battlefield, false));
    moves[1].controller = P;
    // Both the entry bonus and the doubler apply only to the provider's
    // controller. The opponent's planeswalker keeps its printed loyalty.
    let expected = [0, 12, 4, 0];
    let before = g.snapshot();
    let world = FundingState::from_game(
        &g,
        &FundingGoal {
            actor: P,
            required: [0; 6],
            generic: 0,
            reserve: None,
            source: None,
        },
    );
    assert!(world.after_entries(moves.to_vec(), &[], &mut |next| {
        assert_eq!(
            ids.map(|id| CharacteristicWorld::counter_count(next, id, CounterKind::Loyalty)),
            expected
        );
        true
    }));
    assert_eq!(g.snapshot(), before);
    g.stage_entries(moves.to_vec(), None);
    g.advance_entries();
    assert!(g.state.entry_batch.is_none());
    assert_eq!(
        ids.map(|id| g.counter_count(id, CounterKind::Loyalty)),
        expected
    );
    assert_eq!(g.object_view(ours).controller, P);
}

#[test]
fn loyalty_entry_work_is_linear_in_providers_plus_entrants() {
    let _scope = fixture_rules::activate(&[(Card::from_name(PROVIDER).unwrap(), &LOYALTY)]);
    fn work(providers: usize, entrants: usize) -> usize {
        let mut g = scenario(P);
        for _ in 0..providers {
            put(&mut g, P, PROVIDER, Zone::Battlefield);
        }
        let moves = (0..entrants)
            .map(|_| {
                let id = put(&mut g, P, WALKER, Zone::Graveyard);
                g.entry_move(id, Zone::Battlefield, false)
            })
            .collect::<Vec<_>>();
        let fits = |budget| {
            let mut batch = moves.clone();
            Game::limit_next_legality_check(budget);
            if g.check_work(|| g.add_entry_counter_bonuses(&mut batch, false))
                .is_none()
            {
                return false;
            }
            assert!(
                batch
                    .iter()
                    .zip(&moves)
                    .all(|(after, before)| after.counters.loyalty
                        == before.counters.loyalty + providers as u64)
            );
            true
        };
        // Include the shared ability-removal query in the provider allowance.
        // Compare actual charged work at fourfold width as well as the ceiling.
        let (mut low, mut high) = (0, 32 * providers + 8 * entrants + 32);
        assert!(fits(high), "{providers} providers and {entrants} entries");
        while low < high {
            let middle = (low + high) / 2;
            if fits(middle) {
                high = middle;
            } else {
                low = middle + 1;
            }
        }
        low
    }
    for (p, e) in [(0, 32), (1, 32), (32, 1), (32, 32)] {
        let small = work(p, e);
        let wide = work(
            if p == 1 { 1 } else { 4 * p },
            if e == 1 { 1 } else { 4 * e },
        );
        assert!(
            wide <= 4 * small + 8,
            "entry work grew from {small} to {wide}"
        );
    }
}

#[test]
fn counter_replacement_preflight_scans_the_unchanged_world_once_per_batch() {
    let _scope = fixture_rules::activate(&[
        (Card::from_name(PROVIDER).unwrap(), &LOYALTY),
        (Card::from_name("Swiftfoot Boots").unwrap(), &DOUBLE),
    ]);
    for (providers, entrants) in [(1, 96), (96, 1), (96, 96)] {
        let mut g = scenario(P);
        for _ in 0..providers {
            put(&mut g, P, PROVIDER, Zone::Battlefield);
        }
        let mut moves = (0..entrants)
            .map(|_| {
                let id = put(&mut g, P, WALKER, Zone::Graveyard);
                let mut movement = g.entry_move(id, Zone::Battlefield, false);
                g.initialize_entry_counters(&mut movement);
                movement
            })
            .collect::<Vec<_>>();
        g.add_entry_counter_bonuses(&mut moves, false);
        for expected in [false, true] {
            if expected {
                put(&mut g, P, "Swiftfoot Boots", Zone::Battlefield);
            }
            Game::limit_next_legality_check(16 * (providers + entrants + 1));
            assert_eq!(
                g.check_work(|| g.batch_has_counter_replacements(&moves)),
                Some(expected),
                "{providers} providers and {entrants} entries"
            );
        }
    }
}
