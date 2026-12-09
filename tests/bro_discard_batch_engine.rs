//! A kind-qualified simultaneous discard is one event for its printed trigger limit.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const WATCHER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OncePerTurn(&TriggerCondition::DiscardedKindsOneOrMore {
            relation: CastRelation::You,
            kinds: 16,
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::Fixed([
            0, 0, 0, 2, 0, 0,
        ]))],
    }],
    ..CardRules::EMPTY
};

#[test]
fn simultaneous_artifacts_queue_one_normal_trigger_for_that_source_each_turn() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &WATCHER)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let nonartifact = put(&mut game, player, "Forest", Zone::Hand);
        let opposing = put(&mut game, player.other(), "Short Bow", Zone::Hand);
        game.discard_batch(&[nonartifact, opposing], None);
        assert!(game.state.pending_triggers.is_empty());
        let one = put(&mut game, player, "Short Bow", Zone::Hand);
        let two = put(&mut game, player, "Short Bow", Zone::Hand);
        let land = put(&mut game, player, "Forest", Zone::Hand);
        let red = game.state.players[player.index()].mana[3];
        game.discard_batch(&[one, two, land], None);
        assert_eq!(game.state.pending_triggers.len(), 1);
        assert_eq!(
            game.state.pending_triggers[0].discard_event.unwrap().amount,
            2
        );
        game.prepare_triggers();
        assert_eq!(game.state.stack.len(), 1);
        assert_eq!(game.state.players[player.index()].mana[3], red);

        let third = put(&mut game, player, "Short Bow", Zone::Hand);
        game.discard_batch(&[third], None);
        assert!(game.state.pending_triggers.is_empty());
        let mut branch = game.clone();
        let spell = put(&mut branch, player, "Spider-Sense", Zone::Hand);
        let trigger = branch.state.stack.last().unwrap().id;
        cast(&mut branch, spell, Some(Target::Stack(trigger)));
        settle(&mut branch);
        assert_eq!(branch.state.stack.len(), 0);
        let another = put(&mut branch, player, "Short Bow", Zone::Hand);
        branch.discard_batch(&[another], None);
        assert!(branch.state.pending_triggers.is_empty());

        settle(&mut game);
        assert_eq!(game.state.players[player.index()].mana[3], red + 2);
        game.state.turn += 1;
        game.state.active = player.other();
        game.begin_turn();
        let fresh = put(&mut game, player, "Short Bow", Zone::Hand);
        game.discard_batch(&[fresh], None);
        assert_eq!(game.state.pending_triggers.len(), 1);
        assert_eq!(
            game.state.pending_triggers[0].discard_event.unwrap().amount,
            1
        );
    }
}
