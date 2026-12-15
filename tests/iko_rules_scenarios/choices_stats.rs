//! Late choices involving signed power, departure facts and exact current permanents.
use super::choices_common::*;
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const COUNT: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::DrawScaled(
            PlayerSet::Controller,
            AmountValue::OtherControlledPermanentsManaValueAtLeast(3),
        )],
    }],
    ..CardRules::EMPTY
};

#[test]
fn qualifying_permanents_use_live_control_and_exclude_only_the_original_incarnation() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &COUNT)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Hill Giant", Zone::Hand);
    let artifact = put(&mut g, p, "Urza's Sylex", Zone::Battlefield);
    let borrowed = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    put(&mut g, p, "Forest", Zone::Battlefield);
    put(&mut g, p, "Hill Giant", Zone::Graveyard);
    cast(&mut g, source, None);
    resolve(&mut g);
    let mut original = g.clone();
    settle(&mut original);
    assert_eq!(original.hand_count(p), 1);
    let mut change = g.clone();
    change.record_control(change.object_ref(borrowed), p, None);
    settle(&mut change);
    assert_eq!(change.hand_count(p), 2);
    let mut none = g.clone();
    none.move_object(artifact, Zone::Graveyard);
    settle(&mut none);
    assert_eq!(none.hand_count(p), 0);
    g.move_object(source, Zone::Exile);
    g.move_object(source, Zone::Battlefield);
    g.prepare_triggers();
    assert_eq!(g.state.stack.len(), 2);
    settle(&mut g);
    // The old trigger counts the new object. The new trigger omits itself.
    assert_eq!(g.hand_count(p), 3);
}

const MATCH_SOURCE: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::Filtered {
            base: &object(TargetZone::Battlefield, 0, 0),
            predicate: &TargetPredicate::Subtype("Human"),
        }),
        program: &[
            Instruction::May { skip: 1 },
            Instruction::SetBaseStatsFromSource {
                subject: Subject::Targets,
            },
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn source_stats_use_signed_last_known_values_and_preserve_the_recipients_counters() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &MATCH_SOURCE)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let giant = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let human = put(&mut g, p, "Novice Inspector", Zone::Battlefield);
    let opponent = put(&mut g, p.other(), "Novice Inspector", Zone::Battlefield);
    g.add_counter(human, CounterKind::PlusOne, 1);
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: giant });
    act(&mut g, Action::FinishAttackers);
    for id in [giant, opponent] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    reject(&mut g, Action::FinishTargets);
    aim(&mut g, Target::Card(human));
    g.state.objects[giant as usize].growth = Stats {
        power: -5,
        toughness: 4,
    };
    let mut live = g.clone();
    resolve(&mut live);
    branch(&mut live, Action::ChooseOptional { accept: true });
    settle(&mut live);
    assert_eq!(stats(&live, human), (-1, 8));
    g.move_object(giant, Zone::Graveyard);
    g.move_object(giant, Zone::Battlefield);
    resolve(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(stats(&decline, human), (2, 3));
    branch(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    assert_eq!(stats(&g, human), (-1, 8));
    g.finish_cleanup();
    assert_eq!(stats(&g, human), (2, 3));
}

const CHOOSE_SMALLER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::If {
                guard: StepGuard::ControlsGreatestCreaturePower,
                skip: 2,
            },
            Instruction::Draw(PlayerSet::Controller, 1),
            Instruction::Skip(2),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::RememberPermanents {
                    require_battlefield_source: false,
                },
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    keywords: Keywords::NONE,
                    kinds: 1,
                    source_only: false,
                    nonland: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
                amount: 1,
                optional_skip: None,
            },
            Instruction::PutRememberedPermanentCounters {
                kind: CounterKind::PlusOne,
                amount: 1,
            },
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn a_tie_draws_instead_of_choosing_and_a_smaller_creature_needs_no_target() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &CHOOSE_SMALLER)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    g.state.objects[bear as usize].gained_keywords = Keywords::PROTECTION_BLUE;
    let other = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let spell = put(&mut g, p, "Divination", Zone::Hand);
    cast(&mut g, spell, None);
    let mut tied = g.clone();
    settle(&mut tied);
    assert_eq!(tied.hand_count(p), 1);
    let mut empty = g.clone();
    empty.move_object(bear, Zone::Exile);
    settle(&mut empty);
    assert_eq!(empty.hand_count(p), 0);
    g.add_counter(other, CounterKind::PlusOne, 1);
    resolve(&mut g);
    let invalid = pick(&g, other);
    reject(&mut g, invalid);
    reject(&mut g, Action::FinishEffectChoice);
    let choose = pick(&g, bear);
    branch(&mut g, choose);
    settle(&mut g);
    assert_eq!(g.hand_count(p), 0);
    assert_eq!(g.counter_count(bear, CounterKind::PlusOne), 1);
    assert_eq!(g.state.objects[bear as usize].targeted_this_turn_by, 0);
}
