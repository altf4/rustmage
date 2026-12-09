//! Turn history records which player played a card from exile on commitment.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const NO_EXILE_PLAY: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::NoCardPlayedFromExileThisTurn,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 3)],
    }],
    ..CardRules::EMPTY
};

fn end_step(game: &mut Game) {
    game.begin_step(Step::End);
    game.give_priority();
    game.prepare_triggers();
}

#[test]
fn a_land_play_from_either_players_exile_counts_before_the_watcher_enters() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &NO_EXILE_PLAY)]);
    for player in [Player::P0, Player::P1] {
        for owner in [player, player.other()] {
            let mut game = scenario(player);
            let land = put(&mut game, owner, "Forest", Zone::Exile);
            game.grant_exile_play_permission(player, game.object_ref(land), false);
            let before = game.snapshot();
            let revision = game.revision();
            let play = Action::PlayLand { card: land };
            let index = game
                .legal_actions()
                .iter()
                .position(|a| *a == play)
                .unwrap();
            let mut indexed = game.clone();
            indexed.apply_index(player, revision, index).unwrap();
            act(&mut game, play);
            assert_eq!(indexed.snapshot(), game.snapshot());
            put(&mut game, player, "Hill Giant", Zone::Battlefield);
            assert!(
                game.observe(player).turn_facts.unwrap()[player.index()].played_card_from_exile
            );
            assert!(
                !game.state.players[player.other().index()]
                    .turn_facts
                    .played_card_from_exile
            );
            end_step(&mut game);
            assert!(game.state.stack.is_empty());

            indexed.restore(&before).unwrap();
            indexed.move_object(land, Zone::Battlefield);
            put(&mut indexed, player, "Hill Giant", Zone::Battlefield);
            end_step(&mut indexed);
            assert_eq!(indexed.state.stack.len(), 1);
            settle(&mut indexed);
            assert_eq!(indexed.state.players[player.index()].life, 23);
        }
    }
}

#[test]
fn an_exile_cast_in_response_rechecks_the_guard_and_a_hand_cast_keeps_it() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &NO_EXILE_PLAY)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let shock = put(&mut game, player.other(), "Shock", Zone::Exile);
        let shock_in_hand = put(&mut game, player, "Shock", Zone::Hand);
        game.grant_exile_play_permission(player, game.object_ref(shock), false);
        end_step(&mut game);
        assert_eq!(game.state.stack.len(), 1);
        let mut hand = game.clone();
        cast(
            &mut hand,
            shock_in_hand,
            Some(Target::Player(player.other())),
        );
        settle(&mut hand);
        assert_eq!(hand.state.players[player.index()].life, 23);

        act(&mut game, Action::AnnounceExile { card: shock });
        assert!(
            !game.state.players[player.index()]
                .turn_facts
                .played_card_from_exile
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(player.other()),
            },
        );
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        pay(&mut game);
        assert!(
            game.state.players[player.index()]
                .turn_facts
                .played_card_from_exile
        );
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 20);
    }
}
