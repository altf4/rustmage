//! A successful return can grant lasting haste and bind its exact entrant to the controller's next end step.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const RETURN: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::BeginCombat,
                relation: CastRelation::You,
                guard: StepGuard::Always,
            },
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
                base: &TargetRule::Object {
                    zone: TargetZone::Graveyard,
                    kinds: 0,
                    relation: 0,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                predicate: &TargetPredicate::Subtype("Vehicle"),
            })),
            program: &[
                Instruction::CaptureEntryResult,
                Instruction::ReturnTargets(ReturnSpec::YOUR_CONTROL),
                Instruction::GrantEntryResultKeywords {
                    keywords: Keywords::HASTE,
                    permanent: true,
                },
                Instruction::ScheduleStepWithEntryResult {
                    step: TriggerStep::End,
                    relation: CastRelation::You,
                    ability: 1,
                },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::ReturnDelayedBattlefieldObjectsToHand],
        },
    ],
    ..CardRules::EMPTY
};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn a_returned_vehicle_follows_its_original_controllers_next_end_step_and_incarnation() {
    let _rules = fixture_rules::activate(&[(Card::GoblinPiker, &RETURN)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = put(&mut game, player, "Goblin Piker", Zone::Battlefield);
        let vehicle = put(&mut game, player, "Unlicensed Hearse", Zone::Graveyard);
        put(&mut game, player, "Cultivator's Caravan", Zone::Graveyard);
        let enemy = put(
            &mut game,
            player.other(),
            "Unlicensed Hearse",
            Zone::Graveyard,
        );
        let land = put(&mut game, player, "Forest", Zone::Graveyard);
        passes(&mut game);
        let target = |id| Action::ChooseTarget {
            target: Target::Card(id),
        };
        reject(&mut game, target(enemy));
        reject(&mut game, target(land));
        let action = target(vehicle);
        let idx = game
            .legal_actions()
            .iter()
            .position(|a| a == &action)
            .unwrap();
        let mut indexed = game.clone();
        indexed
            .apply_index(player, indexed.revision(), idx)
            .unwrap();
        act(&mut game, action);
        assert_eq!(game.snapshot(), indexed.snapshot());
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        game.move_object(source, Zone::Exile);
        let mut stale = game.clone();
        stale.move_object(vehicle, Zone::Exile);
        stale.move_object(vehicle, Zone::Graveyard);
        settle(&mut stale);
        assert_eq!(stale.object_view(vehicle).zone, Zone::Graveyard);
        assert!(stale.observe(player).delayed_steps.is_none());
        settle(&mut game);
        assert_eq!(game.object_view(vehicle).zone, Zone::Battlefield);
        assert!(game.keywords(vehicle).contains(Keywords::HASTE));
        let returned = game.snapshot();
        game.finish_cleanup();
        assert!(game.keywords(vehicle).contains(Keywords::HASTE));
        game.state.active = player.other();
        game.state.priority = player.other();
        game.state.step = Step::Main2;
        passes(&mut game);
        assert!(game.state.stack.is_empty());
        assert_eq!(game.object_view(vehicle).zone, Zone::Battlefield);
        game.restore(&returned).unwrap();
        game.state.step = Step::Main2;
        passes(&mut game);
        assert_eq!(game.state.stack.len(), 1);
        let mut blinked = game.clone();
        blinked.move_object(vehicle, Zone::Exile);
        blinked.move_object(vehicle, Zone::Battlefield);
        settle(&mut blinked);
        assert_eq!(blinked.object_view(vehicle).zone, Zone::Battlefield);
        assert!(!blinked.keywords(vehicle).contains(Keywords::HASTE));
        settle(&mut game);
        assert_eq!(game.object_view(vehicle).zone, Zone::Hand);
    }
}
