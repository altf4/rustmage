//! Conditional group modifiers, new target acquisitions, and declaration-time defender cohorts.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const GUARD: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::OpponentAttacksYourPlaneswalkers,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 2)],
        },
        TriggeredAbility {
            condition: TriggerCondition::OpponentTargetsControlledPermanent,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        },
    ],
    ..CardRules::EMPTY
};
const TARGETS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 0,
                relation: -1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            min: 2,
            max: 2,
        }),
        &[],
    ),
    ..CardRules::EMPTY
};
const MODIFIER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupTapStateBonus {
            filters: &[CreatureFilter {
                relation: 0,
                other: true,
                subtype: None,
                keyword: Keywords::NONE,
                attacking: false,
                tokens: None,
                artifact: false,
            }],
            tapped: Stats {
                power: 1,
                toughness: 0,
            },
            untapped: Stats {
                power: 0,
                toughness: 1,
            },
        }],
    }],
    ..CardRules::EMPTY
};
const ALL: SacrificeFilter = SacrificeFilter {
    kinds: 0,
    source_only: false,
    other: false,
    tokens: None,
    nonland: false,
    keywords: Keywords::NONE,
    subtype: None,
    artifact_enchantment_or_token: false,
};
const BOUNCE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::PutHandLands {
                maximum: AmountValue::Stat(StatValue::ControllerHandSize),
                tapped: false,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::CONTROLLER_LANDS),
                minimum: 8,
                skip: 2,
            },
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::Discard,
                players: PlayerSet::Controller,
                filter: ALL,
                amount: 1,
                optional_skip: Some(1),
            },
            Instruction::ReturnResolvingSpellToHand,
        ],
    ),
    ..CardRules::EMPTY
};

fn drain(g: &mut Game) {
    for _ in 0..32 {
        if g.state.stack.is_empty()
            && g.state.pending_triggers.is_empty()
            && g.state.ordering_triggers.is_empty()
            && g.state.resolving.is_none()
        {
            return;
        }
        choose(g, |a| matches!(a, Action::Pass | Action::PutTrigger { .. }));
    }
    panic!("outstanding spells or triggers");
}

#[test]
fn opponent_targeting_creates_an_independent_trigger_for_each_permanent_acquired() {
    let _scope =
        fixture_rules::activate(&[(Card::GrizzlyBears, &GUARD), (Card::Divination, &TARGETS)]);
    let p = Player::P0;
    for origin in [p, p.other()] {
        let mut game = scenario(origin);
        let observer = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
        let gear = put(&mut game, p, "Short Bow", Zone::Battlefield);
        let spell = spawn(&mut game, origin, Card::Divination, Zone::Hand);
        let life = game.state.players[p.index()].life;
        announce(
            &mut game,
            spell,
            &[Target::Card(gear), Target::Card(observer)],
        );
        drain(&mut game);
        assert_eq!(
            game.state.players[p.index()].life,
            life + if origin == p { 0 } else { 2 }
        );
    }
}

#[test]
fn attacking_one_or_several_planeswalkers_creates_one_trigger_and_player_only_creates_none() {
    let _scope = fixture_rules::activate(&[(Card::GrizzlyBears, &GUARD)]);
    let p = Player::P1;
    let mut game = scenario(p);
    spawn(&mut game, p.other(), Card::GrizzlyBears, Zone::Battlefield);
    let first = put(
        &mut game,
        p.other(),
        "Ajani, Caller of the Pride",
        Zone::Battlefield,
    );
    let second = put(
        &mut game,
        p.other(),
        "Liliana of the Veil",
        Zone::Battlefield,
    );
    for walker in [first, second] {
        game.add_counter(walker, CounterKind::Loyalty, 4);
    }
    let a = put(&mut game, p, "Goblin Piker", Zone::Battlefield);
    let b = put(&mut game, p, "Goblin Piker", Zone::Battlefield);
    let life = game.state.players[p.other().index()].life;
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for count in 0..=2 {
        let mut branch = game.clone();
        for (index, (card, walker)) in [(a, first), (b, second)].into_iter().enumerate() {
            let action = if index < count {
                Action::AttackPlaneswalker {
                    card,
                    defender: branch.object_ref(walker),
                }
            } else {
                Action::Attack { card }
            };
            act(&mut branch, action);
        }
        act(&mut branch, Action::FinishAttackers);
        branch.move_object(first, Zone::Exile);
        branch.move_object(second, Zone::Exile);
        drain(&mut branch);
        assert_eq!(
            branch.state.players[p.other().index()].life,
            life + if count > 0 { 2 } else { 0 }
        );
    }
}

#[test]
fn a_creatures_current_tap_state_selects_exactly_one_stat_modifier() {
    let _scope = fixture_rules::activate(&[(Card::GrizzlyBears, &MODIFIER)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    let other = put(&mut g, p, "Goblin Piker", Zone::Battlefield);
    let hostile = put(&mut g, p.other(), "Goblin Piker", Zone::Battlefield);
    assert_eq!(stats(&g, source), (2, 2));
    assert_eq!(stats(&g, other), (2, 2));
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    let saved = g.snapshot();
    act(&mut g, Action::Attack { card: other });
    act(&mut g, Action::FinishAttackers);
    assert!(g.object_view(other).tapped);
    assert_eq!(stats(&g, other), (3, 1));
    assert_eq!(stats(&g, hostile), (2, 1));
    g.restore(&saved).unwrap();
    assert_eq!(stats(&g, other), (2, 2));
}

#[test]
fn lands_enter_before_the_optional_discard_returns_the_exact_resolving_spell() {
    let _scope = fixture_rules::activate(&[(Card::Divination, &BOUNCE)]);
    let p = Player::P0;
    let mut g = scenario(p);
    for _ in 0..7 {
        put(&mut g, p, "Forest", Zone::Battlefield);
    }
    let land = put(&mut g, p, "Forest", Zone::Hand);
    let discard = put(&mut g, p, "Hill Giant", Zone::Hand);
    let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
    cast(&mut g, spell, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let mut below = g.clone();
    act(&mut below, Action::FinishLandSelection);
    settle(&mut below);
    assert_eq!(below.object_view(spell).zone, Zone::Graveyard);
    let object = g.object_ref(land);
    act(&mut g, Action::SelectLand { object });
    if g.legal_actions().contains(&Action::FinishLandSelection) {
        act(&mut g, Action::FinishLandSelection);
    }
    assert_eq!(g.object_view(land).zone, Zone::Battlefield);
    let mut declined = g.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    settle(&mut declined);
    assert_eq!(declined.object_view(spell).zone, Zone::Graveyard);
    act(&mut g, Action::Discard { card: discard });
    settle(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Hand);
    assert_eq!(g.object_view(discard).zone, Zone::Graveyard);
}
