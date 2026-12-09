//! Payment, reflexive targeting and the exact combat restriction.

use crate::support::*;
use rustmage_core::{cards::*, engine::*};

#[test]
fn forgehammer_places_oil_and_pays_before_targeting_the_blocker() {
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = put(
        &mut game,
        player,
        "Forgehammer Centurion",
        Zone::Battlefield,
    );
    let artifact = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let victim = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let other = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    game.move_object(artifact, Zone::Graveyard);
    game.move_object(creature, Zone::Graveyard);
    game.prepare_triggers();
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::Oil), 2);
    game.begin_step(Step::Attackers);
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: source });
    act(&mut game, Action::FinishAttackers);
    assert!(game.state.stack.last().unwrap().targets.is_empty());
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(decline.counter_count(source, CounterKind::Oil), 2);
    assert!(decline.can_block_pair(victim, source));
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.counter_count(source, CounterKind::Oil), 0);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(victim),
        },
    );
    settle(&mut game);
    assert!(!game.can_block_pair(victim, source));
    assert!(game.can_block_pair(other, source));
    assert!(!game.combat_restricted(victim, true));
}
