use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const TAKE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
        &[
            Instruction::GainControlUntilEndTurn,
            Instruction::Untap(Subject::Targets),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HASTE,
            },
            Instruction::ScheduleNextEndStepWithTargets { ability: 0 },
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::NONE,
        program: &[Instruction::SacrificeDelayedBattlefieldObjectsAtMostManaValue(3)],
    }],
    ..CardRules::EMPTY
};
const LOSS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::LoseLifeForOwnGraveyardSize(
            PlayerSet::Opponent,
        )],
    ),
    ..CardRules::EMPTY
};

#[test]
fn delayed_sacrifice_rechecks_live_mana_value_at_resolution() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &TAKE)]);
    let player = Player::P0;
    let owner = player.other();
    let mut game = scenario(player);
    let creature = put(&mut game, owner, "Hill Giant", Zone::Battlefield);
    game.state.objects[creature as usize].tapped = true;
    let spell = spawn(&mut game, player, opt, Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(game.object_view(creature).controller, player);
    assert!(!game.object_view(creature).tapped);
    assert!(game.keywords(creature).contains(Keywords::HASTE));
    assert_eq!(game.object_mana_value(creature), 4);

    game.begin_step(Step::End);
    game.give_priority();
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);
    let mut unchanged = game.clone();
    settle(&mut unchanged);
    assert_eq!(unchanged.object_view(creature).zone, Zone::Battlefield);

    let mut changed_controller = game.clone();
    let exact = game.object_ref(creature);
    changed_controller.record_control(exact, owner, None);
    assert_eq!(changed_controller.object_view(creature).controller, owner);
    for branch in [&mut game, &mut changed_controller] {
        branch.apply_temporary_copy(
            exact,
            CopyRecipe::new(Card::GrizzlyBears),
            CopyDeadline::EndOfTurn,
        );
        assert_eq!(branch.object_mana_value(creature), 2);
        settle(branch);
    }
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(
        changed_controller.object_view(creature).zone,
        Zone::Battlefield
    );
}

#[test]
fn graveyard_loss_uses_each_selected_players_own_physical_cards() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &LOSS)]);
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    put(&mut game, player, "Island", Zone::Graveyard);
    put(&mut game, other, "Forest", Zone::Graveyard);
    put(&mut game, other, "Plains", Zone::Graveyard);
    put(&mut game, other, "Swamp", Zone::Graveyard);
    let spell = spawn(&mut game, player, opt, Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 20);
    assert_eq!(game.state.players[other.index()].life, 17);
}
