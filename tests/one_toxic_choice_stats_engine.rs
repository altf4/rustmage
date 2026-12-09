use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const CHOOSE: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::DrawChosenCreatureToxic]),
    ..CardRules::EMPTY
};
const DOUBLE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DoublePlayerCreatureStats(
            PlayerSet::Controller,
        )],
    ),
    ..CardRules::EMPTY
};
const TOXIC: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::HEXPROOF,
    extras: &CardExtras {
        toxic: 2,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn nontargeted_choice_draws_the_chosen_creatures_live_total_toxic() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &CHOOSE), (Card::HillGiant, &TOXIC)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let toxic = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let plain = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let enemy = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
        let spell = put(&mut game, player, "Opt", Zone::Hand);
        cast(&mut game, spell, None);
        game.grant_toxic(
            &[toxic],
            game.object_ref(spell),
            1,
            AnimationDuration::EndOfTurn,
        );
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert!(matches!(game.state.pending, Pending::EffectChoice { .. }));
        let enemy = game.object_ref(enemy);
        reject(&mut game, Action::ChooseEffectObject { object: enemy });
        let saved = game.snapshot();
        let action = Action::ChooseEffectObject {
            object: game.object_ref(toxic),
        };
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == action)
            .unwrap();
        let mut branch = game.clone();
        branch.apply_index(player, game.revision(), index).unwrap();
        act(&mut game, action);
        assert_eq!(game.snapshot(), branch.snapshot());
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 3);
        branch.restore(&saved).unwrap();
        let alternative = Action::ChooseEffectObject {
            object: branch.object_ref(plain),
        };
        act(&mut branch, alternative);
        assert_eq!(
            branch.state.players[player.index()].cards_drawn_this_turn,
            0
        );
    }
}

#[test]
fn doubling_locks_each_creatures_signed_stats_and_excludes_later_entrants() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &DOUBLE)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let negative = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let large = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let opposing = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        game.state.objects[negative as usize].growth.power = -4;
        game.add_counter(large, CounterKind::PlusOne, 1);
        let spell = put(&mut game, player, "Opt", Zone::Hand);
        cast(&mut game, spell, None);
        settle(&mut game);
        assert_eq!(stats(&game, negative), (-4, 4));
        assert_eq!(stats(&game, large), (8, 8));
        assert_eq!(stats(&game, opposing), (2, 2));

        let later = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        assert_eq!(stats(&game, later), (2, 2));
        game.add_counter(large, CounterKind::PlusOne, 1);
        assert_eq!(stats(&game, large), (9, 9));
        game.finish_cleanup();
        assert_eq!(stats(&game, large), (5, 5));
    }
}
