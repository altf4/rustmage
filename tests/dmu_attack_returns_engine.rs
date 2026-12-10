//! Exact attacking entries and a delayed sacrifice after the spell leaves.
mod support;

use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;
use support::*;

const FROM_GRAVEYARD: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::CreaturesAttackDeclared {
                minimum: 3,
                power_min: None,
                guard: StepGuard::Always,
            },
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayMana {
                cost: ManaCost {
                    colored: [0, 0, 0, 2, 0, 0],
                    generic: 0,
                },
                skip: 1,
            },
            Instruction::ReturnSourceTappedAttackingWithCounter(CounterKind::PlusOne),
        ],
    }],
    ..CardRules::EMPTY
};
const STEAL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[
            Instruction::GainControlUntilEndTurn,
            Instruction::SacrificeTargetsAtNextEndStep,
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn declared_three_allows_exact_graveyard_return_tapped_attacking_with_entry_counter() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &FROM_GRAVEYARD)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
    let origin = game.object_ref(source);
    let attackers = [(); 3].map(|_| put(&mut game, player, "Bear Cub", Zone::Battlefield));
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for &card in &attackers[..2] {
        act(&mut game, Action::Attack { card });
    }
    let mut below_threshold = game.clone();
    act(&mut below_threshold, Action::FinishAttackers);
    assert!(below_threshold.state.stack.is_empty());
    act(&mut game, Action::Attack { card: attackers[2] });
    act(&mut game, Action::FinishAttackers);
    let trigger = game.state.stack.last().expect("graveyard attack trigger");
    assert_eq!(trigger.source().unwrap().object, origin);
    assert_eq!(trigger.controller, player);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    assert_eq!(decline.object_view(source).zone, Zone::Graveyard);
    act(
        &mut game,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 2, 0, 0],
        },
    );
    let entry = game.object_view(source);
    assert_eq!(entry.zone, Zone::Battlefield);
    assert!(entry.tapped);
    assert_eq!(entry.counters.plus_one, 1);
    assert!(game.state.attackers.iter().any(|row| row.card == source));
    assert_eq!(game.state.selected_attackers.len(), 0);
}

#[test]
fn delayed_sacrifice_uses_the_original_creature_without_targeting_again() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &STEAL)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Divination", Zone::Hand);
    let stolen = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    cast(&mut game, spell, Some(Target::Card(stolen)));
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(game.object_view(stolen).controller, player);
    let original = game.object_ref(stolen);
    game.grant_keyword_effects(&[stolen], original, Keywords::HEXPROOF);
    let mut new_incarnation = game.clone();
    new_incarnation.move_object(stolen, Zone::Exile);
    new_incarnation.move_object(stolen, Zone::Battlefield);
    for branch in [&mut game, &mut new_incarnation] {
        branch.begin_step(Step::End);
        branch.give_priority();
        branch.prepare_triggers();
        assert!(branch.state.stack.last().unwrap().targets.is_empty());
        settle(branch);
    }
    assert_eq!(game.object_view(stolen).zone, Zone::Graveyard);
    assert_eq!(new_incarnation.object_view(stolen).zone, Zone::Battlefield);
}
