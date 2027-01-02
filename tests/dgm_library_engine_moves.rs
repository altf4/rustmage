//! Resolution-time discards, uniform graveyard selection and batched reveals.
use crate::{
    flows::{advance, attack, start_step},
    forks::branch,
    passes,
    support::*,
};
use rustmage as _;
use rustmage_core::{
    cards::{
        authored::{CardRules, one},
        *,
    },
    engine::*,
    rng::Rng,
};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const DRAW_DISCARD: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::draw(3),
            Instruction::Discard {
                players: PlayerSet::Controller,
                amount: DiscardAmount::Cards(AmountValue::Fixed(1)),
                remember: Some(DiscardResult::ManaValue),
            },
            Instruction::damage_amount(AmountValue::PaidDiscardManaValue),
        ],
    ),
    ..CardRules::EMPTY
};
const NO_DRAW: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CantDrawCards],
    }],
    ..CardRules::EMPTY
};

#[test]
fn only_the_private_discard_is_used_for_damage_in_this_resolution() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &DRAW_DISCARD)]);
    for (discard, value) in [
        ("Fire // Ice", 4),
        ("Silver Scrutiny", 2),
        ("Stonecoil Serpent", 0),
        ("Forest", 0),
    ] {
        for replaced in [false, true] {
            let mut g = scenario(P);
            if replaced {
                put(&mut g, Q, "Rest in Peace", Zone::Battlefield);
            }
            let spell = put(&mut g, P, "Divination", Zone::Hand);
            let card = put(&mut g, P, discard, Zone::Library);
            let other = put(&mut g, Q, "Shock", Zone::Hand);
            cast(&mut g, spell, Some(Target::Player(Q)));
            passes(&mut g);
            assert_eq!(g.state.players[0].cards_drawn_this_turn, 3);
            assert_eq!(
                g.state.pending,
                Pending::EffectDiscard {
                    player: P,
                    remaining: 1
                }
            );
            assert_eq!(g.state.players[1].life, 20);
            assert!(!g.observe(Q).objects.iter().any(|o| o.id == card));
            reject(&mut g, Action::Discard { card: other });
            branch(&mut g, Action::Discard { card });
            assert_eq!(
                g.object_view(card).zone,
                if replaced {
                    Zone::Exile
                } else {
                    Zone::Graveyard
                }
            );
            assert_eq!(g.state.players[1].life, 20 - value);
            assert_eq!(g.state.pending, Pending::Priority);
            assert!(g.state.stack.is_empty());
            assert!(g.state.resolving.is_none());
        }
    }
}

#[test]
fn losing_the_only_target_skips_drawing_and_an_empty_discard_records_zero() {
    let _rules = fixture_rules::activate(&[
        (Card::Divination, &DRAW_DISCARD),
        (Card::GrizzlyBears, &NO_DRAW),
    ]);
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Divination", Zone::Hand);
    let target = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    cast(&mut g, spell, Some(Target::Card(target)));
    let mut illegal = g.clone();
    illegal.move_object(target, Zone::Hand);
    illegal.move_object(target, Zone::Battlefield);
    settle(&mut illegal);
    assert_eq!(illegal.state.players[0].cards_drawn_this_turn, 0);
    assert_eq!(illegal.object_view(target).damage, 0);
    put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let mut empty = g.clone();
    settle(&mut empty);
    assert_eq!(empty.state.players[0].cards_drawn_this_turn, 0);
    assert_eq!(empty.object_view(target).damage, 0);
    let card = put(&mut g, P, "Shock", Zone::Hand);
    passes(&mut g);
    branch(&mut g, Action::Discard { card });
    assert_eq!(g.object_view(target).damage, 1);
}

const RETURN: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::ReturnRandomGraveyardCardByType],
    )],
    ..CardRules::EMPTY
};

#[test]
fn upkeep_samples_the_whole_graveyard_after_responses_and_preserves_public_returns() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &RETURN)]);
    let mut root = scenario(P);
    let source = put(&mut root, P, "Hill Giant", Zone::Battlefield);
    let land = put(&mut root, P, "Island", Zone::Graveyard);
    let bear = put(&mut root, P, "Grizzly Bears", Zone::Graveyard);
    let opponent = put(&mut root, Q, "Grizzly Bears", Zone::Graveyard);
    let response = put(&mut root, P, "Shock", Zone::Hand);
    let initial = root.state.rng;
    start_step(&mut root, Step::Upkeep);
    assert_eq!(root.state.stack.len(), 1);
    assert!(root.state.stack[0].targets.is_empty());
    assert_eq!(root.state.rng, initial);
    cast(&mut root, response, Some(Target::Player(Q)));
    passes(&mut root);
    assert_eq!(root.object_view(response).zone, Zone::Graveyard);
    root.move_object(source, Zone::Exile);
    act(&mut root, Action::Pass);
    let cards = [land, bear, response];
    let mut seen = [false; 3];
    for seed in 0..32 {
        let mut g = root.clone();
        g.state.rng = Rng(seed);
        let mut expected = g.state.rng;
        let index = expected.below(3) as usize;
        if std::mem::replace(&mut seen[index], true) {
            continue;
        }
        let before = g.snapshot();
        branch(&mut g, Action::Pass);
        assert_eq!(g.state.rng, expected);
        assert_eq!(g.object_view(opponent).zone, Zone::Graveyard);
        for (i, id) in cards.into_iter().enumerate() {
            let zone = if i != index {
                Zone::Graveyard
            } else if id == bear {
                Zone::Battlefield
            } else {
                Zone::Hand
            };
            assert_eq!(g.object_view(id).zone, zone);
            if zone == Zone::Hand {
                assert!(g.observe(Q).known_hand.contains(&g.object_ref(id)));
                assert!(g.observe(Q).objects.iter().any(|o| o.id == id));
            }
        }
        let after = g.snapshot();
        g.restore(&before).unwrap();
        act(&mut g, Action::Pass);
        assert_eq!(g.snapshot(), after);
    }
    assert_eq!(seen, [true; 3]);
}

#[test]
fn a_prohibited_or_replaced_entry_has_no_second_draw_or_fallback_to_hand() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &RETURN)]);
    for (effect, destination) in [
        ("Grafdigger's Cage", Zone::Graveyard),
        ("Containment Priest", Zone::Exile),
        ("Authority of the Consuls", Zone::Battlefield),
    ] {
        let mut g = scenario(P);
        put(&mut g, P, "Hill Giant", Zone::Battlefield);
        put(&mut g, Q, effect, Zone::Battlefield);
        let bear = put(&mut g, P, "Grizzly Bears", Zone::Graveyard);
        let other = put(&mut g, P, "Forest", Zone::Graveyard);
        let seed = (0..16).find(|&n| Rng(n).below(2) == 0).unwrap();
        let mut expected = Rng(seed);
        expected.below(2);
        g.state.rng = Rng(seed);
        start_step(&mut g, Step::Upkeep);
        settle(&mut g);
        assert_eq!(g.state.rng, expected);
        assert_eq!(g.object_view(bear).zone, destination);
        assert_eq!(g.object_view(other).zone, Zone::Graveyard);
        if destination == Zone::Battlefield {
            assert!(g.object_view(bear).tapped);
        }
    }
    let mut g = scenario(P);
    put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let before = g.state.rng;
    start_step(&mut g, Step::Upkeep);
    settle(&mut g);
    assert_eq!(g.state.rng, before);
    assert_eq!(g.hand_count(P), 0);
}

const PREFIX: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::DOUBLE_STRIKE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[Instruction::RevealUntilLandsToGraveyard {
            players: PlayerSet::DamagedPlayer,
            count: 4,
        }],
    )],
    // This would change the result of a mill instruction.
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentMillAdditional(3)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn each_combat_hit_reveals_exactly_through_land_four_without_milling_or_drawing() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &PREFIX)]);
    let mut g = scenario(P);
    let source = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let original = g.state.players[1].library.clone();
    let prefix = [
        "Shock",
        "Island",
        "Swamp",
        "Divination",
        "Mountain",
        "Forest",
    ];
    for _ in 0..2 {
        for name in prefix.into_iter().rev() {
            put(&mut g, Q, name, Zone::Library);
        }
    }
    attack(&mut g, source);
    for (remaining, life) in [(1, 18), (0, 16)] {
        advance(&mut g, |g| {
            g.state.players[1].life == life && !g.state.stack.is_empty()
        });
        let moved: Vec<_> = g.state.players[1]
            .library
            .iter()
            .rev()
            .take(prefix.len())
            .copied()
            .collect();
        assert!(g.state.stack[0].targets.is_empty());
        act(&mut g, Action::Pass);
        assert!(!g.observe(P).objects.iter().any(|o| moved.contains(&o.id)));
        branch(&mut g, Action::Pass);
        for viewer in [P, Q] {
            let reveals = g.observe(viewer).zone_reveals;
            assert_eq!(
                reveals.iter().map(|r| r.card.name()).collect::<Vec<_>>(),
                prefix
            );
            assert!(
                reveals
                    .iter()
                    .all(|r| r.owner == Q && r.from == Zone::Library)
            );
        }
        assert!(
            moved
                .iter()
                .all(|&id| g.object_view(id).zone == Zone::Graveyard)
        );
        assert_eq!(
            g.state.players[1].library.len(),
            original.len() + remaining * prefix.len()
        );
        assert_eq!(g.state.players[1].cards_drawn_this_turn, 0);
    }
    assert_eq!(g.state.players[1].library, original);
}

#[test]
fn short_or_empty_reveal_stops_at_exhaustion_and_honors_replaced_destinations() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &PREFIX)]);
    for count in [0, 3] {
        let mut g = scenario(P);
        for id in g.state.players[1].library.clone() {
            g.move_object(id, Zone::Exile);
        }
        let ids: Vec<_> = (0..count)
            .map(|_| put(&mut g, Q, "Island", Zone::Library))
            .collect();
        let source = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        put(&mut g, P, "Rest in Peace", Zone::Battlefield);
        attack(&mut g, source);
        advance(&mut g, |g| !g.state.stack.is_empty());
        passes(&mut g);
        assert_eq!(g.observe(P).zone_reveals.len(), count);
        assert!(ids.iter().all(|&id| g.object_view(id).zone == Zone::Exile));
        assert!(g.state.players[1].library.is_empty());
        assert_eq!(g.outcome(), None);
    }
}
