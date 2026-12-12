//! Optional sacrifice for a returned permanent uses the graveyard target's current card types.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const CALL: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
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
            predicate: &TargetPredicate::Kinds(1 | 2 | 16 | 32 | 64 | 256),
        })),
        program: &[
            Instruction::MaySacrificeMatchingTargetCardType { skip: 3 },
            Instruction::CaptureEntryResult,
            Instruction::ReturnToBattlefieldUnderControl,
            Instruction::GrantEntryResultPermanentAbility(
                SelfGrantedAbilityKind::ExileOnLeavingBattlefield,
            ),
        ],
    }],
    ..CardRules::EMPTY
};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn matching_any_target_card_type_pays_the_cost_and_only_the_returned_incarnation_gets_the_grant() {
    let source_card = Card::from_name("Phyrexian Arena").unwrap();
    let _rules = fixture_rules::activate(&[(source_card, &CALL)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let provider = spawn(&mut game, player, source_card, Zone::Battlefield);
        let target = put(&mut game, player, "Burnished Hart", Zone::Graveyard);
        let artifact = put(&mut game, player, "Candy Trail", Zone::Battlefield);
        let creature = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let land = put(&mut game, player, "Forest", Zone::Battlefield);
        let foreign = put(&mut game, player.other(), "Candy Trail", Zone::Battlefield);

        game.state.step = Step::Main2;
        passes(&mut game);
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        game.move_object(provider, Zone::Exile);
        let mut stale_target = game.clone();
        stale_target.move_object(target, Zone::Exile);
        stale_target.move_object(target, Zone::Graveyard);
        settle(&mut stale_target);
        assert_eq!(stale_target.object_view(creature).zone, Zone::Battlefield);
        assert_eq!(stale_target.object_view(target).zone, Zone::Graveyard);

        passes(&mut game);
        let snapshot = game.snapshot();
        let sacrifice = |game: &Game, card| Action::Sacrifice {
            object: game.object_ref(card),
        };
        for card in [land, foreign] {
            let action = sacrifice(&game, card);
            reject(&mut game, action);
        }
        act(&mut game, Action::DeclineEffectPayment);
        assert_eq!(game.object_view(target).zone, Zone::Graveyard);

        for cost in [artifact, creature] {
            game.restore(&snapshot).unwrap();
            let action = sacrifice(&game, cost);
            let index = game
                .legal_actions()
                .iter()
                .position(|legal| *legal == action)
                .unwrap();
            let mut indexed = game.clone();
            indexed
                .apply_index(player, indexed.revision(), index)
                .unwrap();
            act(&mut game, action);
            assert_eq!(game.snapshot(), indexed.snapshot());
            assert_eq!(game.object_view(cost).zone, Zone::Graveyard);
            assert_eq!(game.object_view(target).zone, Zone::Battlefield);
            for destination in [Zone::Hand, Zone::Graveyard, Zone::Library] {
                let mut moved = game.clone();
                moved.move_object(target, destination);
                assert_eq!(moved.object_view(target).zone, Zone::Exile);
            }
            game.move_object(target, Zone::Exile);
            game.move_object(target, Zone::Battlefield);
            game.move_object(target, Zone::Hand);
            assert_eq!(game.object_view(target).zone, Zone::Hand);
        }

        game.restore(&snapshot).unwrap();
        put(
            &mut game,
            player.other(),
            "Rest in Peace",
            Zone::Battlefield,
        );
        let redirected = sacrifice(&game, artifact);
        act(&mut game, redirected);
        assert_eq!(game.object_view(artifact).zone, Zone::Exile);
        assert_eq!(game.object_view(target).zone, Zone::Battlefield);
    }
}
