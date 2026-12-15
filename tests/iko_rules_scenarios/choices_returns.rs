//! Exact return cohorts and post-movement choices.
use super::choices_common::*;
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const GRAVE_CREATURE: TargetRule = object(TargetZone::Graveyard, 1, 0);
const RETURN_COUNTERS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Grouped {
                base: &GRAVE_CREATURE,
                constraint: TargetGroupConstraint::TotalManaValueAtMost(3),
            },
            min: 0,
            max: 2,
        }),
        &[
            Instruction::CaptureEntryResult,
            Instruction::ReturnAllTargetsToBattlefield,
            Instruction::ChooseEntryResultCounter(CounterKind::Deathtouch),
            Instruction::ChooseEntryResultCounter(CounterKind::Menace),
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn counter_choices_are_ordered_and_follow_only_the_returned_incarnations() {
    let _fixture = fixture_rules::activate(&[(Card::Divination, &RETURN_COUNTERS)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let small = put(&mut g, p, "Savannah Lions", Zone::Graveyard);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let outside = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, p, "Divination", Zone::Hand);
    announce(&mut g, spell, &[Target::Card(small), Target::Card(bear)]);
    let mut stale = g.clone();
    stale.move_object(small, Zone::Exile);
    stale.move_object(small, Zone::Battlefield);
    resolve(&mut stale);
    let illegal = pick(&stale, small);
    reject(&mut stale, illegal);
    for _ in 0..2 {
        let choose = pick(&stale, bear);
        act(&mut stale, choose);
    }
    settle(&mut stale);
    assert!(stale.keywords(bear).contains(Keywords::MENACE));
    assert!(stale.keywords(bear).contains(Keywords::DEATHTOUCH));
    resolve(&mut g);
    assert_eq!(g.object_view(bear).zone, Zone::Battlefield);
    assert_eq!(g.object_view(small).zone, Zone::Battlefield);
    let not_returned = pick(&g, outside);
    reject(&mut g, not_returned);
    reject(&mut g, Action::FinishEffectChoice);
    let first = pick(&g, small);
    branch(&mut g, first);
    assert!(g.keywords(small).contains(Keywords::DEATHTOUCH));
    assert!(!g.keywords(small).contains(Keywords::MENACE));
    let second = pick(&g, bear);
    branch(&mut g, second);
    settle(&mut g);
    assert!(g.keywords(bear).contains(Keywords::MENACE));
}

const RETURN_FIGHT: CardRules = CardRules {
    effect: Effect::Spell(
        one(GRAVE_CREATURE),
        &[
            Instruction::CaptureEntryResult,
            Instruction::ReturnToBattlefield,
            Instruction::ReflexiveForEntryResult { ability: 0 },
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::Single(TargetSpec {
            rule: object(TargetZone::Battlefield, 1, 1),
            min: 0,
            max: 1,
        }),
        program: &[Instruction::ReflexiveFight],
    }],
    ..CardRules::EMPTY
};

#[test]
fn a_returned_fighter_is_bound_before_aim_and_must_survive_the_response() {
    let _fixture = fixture_rules::activate(&[(Card::Divination, &RETURN_FIGHT)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let giant = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, p, "Divination", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(bear)));
    let mut blocked = g.clone();
    put(
        &mut blocked,
        p.other(),
        "Soulless Jailer",
        Zone::Battlefield,
    );
    settle(&mut blocked);
    assert_eq!(blocked.object_view(bear).zone, Zone::Graveyard);
    resolve(&mut g);
    assert_eq!(g.object_view(bear).zone, Zone::Battlefield);
    let mut decline = g.clone();
    act(&mut decline, Action::FinishTargets);
    settle(&mut decline);
    assert_eq!(decline.object_view(giant).damage, 0);
    aim(&mut g, Target::Card(giant));
    let mut leaves = g.clone();
    leaves.move_object(bear, Zone::Exile);
    leaves.move_object(bear, Zone::Battlefield);
    settle(&mut leaves);
    assert_eq!(leaves.object_view(giant).damage, 0);
    settle(&mut g);
    assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
    assert_eq!(g.object_view(giant).damage, 2);
}

const LESSER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            kinds: 1,
            nontoken: true,
            relation: CastRelation::You,
            destinations: &[Zone::Graveyard],
            ..DepartureRule::ANY
        }),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(2)),
            Instruction::ReturnGraveyardCreatureBelowDepartureManaValue,
        ],
    }],
    ..CardRules::EMPTY
};

fn recover(g: &Game, card: CardId) -> Action {
    Action::SelectGraveyardReturn {
        object: g.object_ref(card),
    }
}

#[test]
fn departure_mana_value_limits_a_mandatory_choice_after_milling() {
    let source = Card::from_name("Nutrient Block").unwrap();
    let _fixture = fixture_rules::activate(&[(source, &LESSER)]);
    let p = Player::P1;
    let mut g = scenario(p);
    spawn(&mut g, p, source, Zone::Battlefield);
    let old = put(&mut g, p, "Savannah Lions", Zone::Graveyard);
    let dead = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let fresh = put(&mut g, p, "Grizzly Bears", Zone::Library);
    let equal = put(&mut g, p, "Hill Giant", Zone::Library);
    g.move_object(dead, Zone::Graveyard);
    g.prepare_triggers();
    assert_eq!(g.state.stack.len(), 1);
    resolve(&mut g);
    assert!(g.legal_actions().contains(&recover(&g, old)));
    assert_eq!(g.object_view(fresh).zone, Zone::Graveyard);
    for card in [dead, equal] {
        let invalid = recover(&g, card);
        reject(&mut g, invalid);
    }
    reject(&mut g, Action::FinishGraveyardReturn);
    let chosen = recover(&g, fresh);
    branch(&mut g, chosen);
    settle(&mut g);
    assert_eq!(g.object_view(fresh).zone, Zone::Hand);
    assert_eq!(g.object_view(old).zone, Zone::Graveyard);
}

const FREE: SacrificeFilter = SacrificeFilter {
    keywords: Keywords::NONE,
    source_only: false,
    kinds: 0,
    nonland: false,
    other: false,
    tokens: None,
    artifact_enchantment_or_token: false,
    subtype: None,
};
const DIFFERENT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::ReturnDifferentNamedPermanents,
            players: PlayerSet::Controller,
            filter: FREE,
            amount: 0,
            optional_skip: None,
        }],
    ),
    ..CardRules::EMPTY
};
#[test]
fn graveyard_return_enforces_different_names_and_enters_lands_and_creatures_together() {
    let _fixture = fixture_rules::activate(&[(Card::Divination, &DIFFERENT)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let duplicate = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let land = put(&mut g, p, "Forest", Zone::Graveyard);
    let instant = put(&mut g, p, "Negate", Zone::Graveyard);
    let other = put(&mut g, p.other(), "Hill Giant", Zone::Graveyard);
    let aura = put(&mut g, p, "Pacifism", Zone::Graveyard);
    let spell = put(&mut g, p, "Divination", Zone::Hand);
    cast(&mut g, spell, None);
    resolve(&mut g);
    let mut none = g.clone();
    act(&mut none, Action::FinishEffectChoice);
    settle(&mut none);
    assert_eq!(none.object_view(land).zone, Zone::Graveyard);
    let choose = recover(&g, bear);
    act(&mut g, choose);
    for card in [duplicate, instant, other, aura] {
        let invalid = recover(&g, card);
        reject(&mut g, invalid);
    }
    let choose = recover(&g, land);
    act(&mut g, choose);
    assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
    branch(&mut g, Action::FinishEffectChoice);
    settle(&mut g);
    for card in [land, bear] {
        assert_eq!(g.object_view(card).zone, Zone::Battlefield);
    }
    assert_eq!(g.object_view(duplicate).zone, Zone::Graveyard);
}

const MILL_BOTH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Mill(PlayerSet::Each, MillAmount::Fixed(4)),
            Instruction::SelectMilled(MilledSelectionSpec {
                filter: MilledFilter::CreatureOfParityAnyOwner(ManaValueParity::Even),
                count: MilledCount::Range {
                    minimum: 1,
                    maximum: 1,
                },
                destination: MilledDestination::Battlefield,
            }),
        ],
    ),
    ..CardRules::EMPTY
};
#[test]
fn even_milled_creatures_are_mandatory_across_owners_and_public_replacements() {
    let _fixture = fixture_rules::activate(&[(Card::Divination, &MILL_BOTH)]);
    let p = Player::P1;
    for replacement in [false, true] {
        let mut g = scenario(p);
        let old = put(&mut g, p.other(), "Hill Giant", Zone::Graveyard);
        let mine = put(&mut g, p, "Grizzly Bears", Zone::Library);
        let theirs = put(&mut g, p.other(), "Hill Giant", Zone::Library);
        let odd = put(&mut g, p.other(), "Savannah Lions", Zone::Library);
        if replacement {
            put(&mut g, p.other(), "Rest in Peace", Zone::Battlefield);
        }
        let spell = put(&mut g, p, "Divination", Zone::Hand);
        cast(&mut g, spell, None);
        resolve(&mut g);
        let select = |card| Action::SelectMilled {
            object: g.object_ref(card),
        };
        let actions = [old, mine, theirs, odd].map(select);
        assert!(g.legal_actions().contains(&actions[1]));
        reject(&mut g, actions[0].clone());
        reject(&mut g, actions[3].clone());
        reject(&mut g, Action::FinishMilledSelection);
        branch(&mut g, actions[2].clone());
        settle(&mut g);
        assert_eq!(g.object_view(theirs).zone, Zone::Battlefield);
        assert_eq!(g.object_view(theirs).controller, p);
        assert_eq!(g.object_view(theirs).owner, p.other());
        assert_eq!(
            g.object_view(mine).zone,
            if replacement {
                Zone::Exile
            } else {
                Zone::Graveyard
            }
        );
    }
}

const DELAY: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::ExileOwnedControlledPermanentsRemember,
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter {
                        other: true,
                        nonland: true,
                        ..FREE
                    },
                    amount: 0,
                    optional_skip: None,
                },
                Instruction::ScheduleStepWithExiledResult {
                    step: TriggerStep::End,
                    relation: CastRelation::Any,
                    ability: 1,
                },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::ReturnDelayedExiledPermanentsToOwners],
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn group_blink_excludes_borrowed_objects_and_returns_only_same_exile_incarnations() {
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &DELAY)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let land = put(&mut g, p, "Scene of the Crime", Zone::Battlefield);
    let borrowed = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    g.state.objects[borrowed as usize].controller = p;
    let keep = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let lost = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let source = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    cast(&mut g, source, None);
    resolve(&mut g);
    resolve(&mut g);
    for card in [borrowed, land, source] {
        let illegal = pick(&g, card);
        reject(&mut g, illegal);
    }
    for card in [keep, lost] {
        let action = pick(&g, card);
        act(&mut g, action);
    }
    assert_eq!(g.object_view(keep).zone, Zone::Battlefield);
    branch(&mut g, Action::FinishEffectChoice);
    settle(&mut g);
    assert_eq!(g.object_view(keep).zone, Zone::Exile);
    g.move_object(lost, Zone::Graveyard);
    g.move_object(lost, Zone::Exile);
    g.move_object(source, Zone::Graveyard);
    g.begin_step(Step::End);
    g.prepare_triggers();
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    assert_eq!(g.object_view(keep).zone, Zone::Battlefield);
    assert_eq!(g.object_view(lost).zone, Zone::Exile);
}
