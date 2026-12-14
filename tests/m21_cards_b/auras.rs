use crate::cast_named;
use crate::flows::resolve;
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

#[test]
fn light_of_promise_uses_each_actual_gain_of_the_creatures_controller() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let creature = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let aura = cast_named(&mut game, "Light of Promise", Some(Target::Card(creature)));
    resolve(&mut game);
    assert_eq!(
        game.object_view(aura).attached_to,
        Some(game.object_ref(creature))
    );
    cast_named(&mut game, "Revitalize", None);
    resolve(&mut game);
    assert_eq!(stats(&game, creature), (2, 2));

    act(&mut game, Action::Pass);
    cast_named(&mut game, "Revitalize", None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let exact_bearer = game.object_ref(creature);
    let grantor = game.object_ref(aura);
    let trigger = game.state.stack.last().unwrap();
    assert_eq!(trigger.controller, opponent);
    assert_eq!(trigger.source.unwrap().object, exact_bearer);
    assert_eq!(
        trigger.attachment_trigger.as_ref().unwrap().grantor,
        grantor
    );
    assert_eq!(trigger.life_event.unwrap().amount, 3);
    let mut blinked = game.clone();
    blinked.move_object(creature, Zone::Exile);
    blinked.move_object(creature, Zone::Battlefield);
    resolve(&mut blinked);
    assert_eq!(blinked.counter_count(creature, CounterKind::PlusOne), 0);

    let mut detached = game.clone();
    detached.move_object(aura, Zone::Graveyard);
    resolve(&mut detached);
    assert_eq!(detached.counter_count(creature, CounterKind::PlusOne), 3);
    resolve(&mut game);
    assert_eq!(stats(&game, creature), (5, 5));
}

#[test]
fn infernal_scarring_draws_for_its_bearers_controller_as_the_bearer_dies() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let creature = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let other = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let aura = cast_named(&mut game, "Infernal Scarring", Some(Target::Card(creature)));
    resolve(&mut game);
    assert_eq!(
        game.object_view(aura).attached_to,
        Some(game.object_ref(creature))
    );
    assert_eq!(stats(&game, creature), (4, 2));
    cast_named(&mut game, "Shock", Some(Target::Card(other)));
    resolve(&mut game);
    assert_eq!(
        game.state.players[opponent.index()].cards_drawn_this_turn,
        0
    );

    let mut removed = game.clone();
    removed.move_object(aura, Zone::Graveyard);
    cast_named(&mut removed, "Shock", Some(Target::Card(creature)));
    resolve(&mut removed);
    assert_eq!(
        removed.state.players[opponent.index()].cards_drawn_this_turn,
        0
    );

    let exact_bearer = game.object_ref(creature);
    cast_named(&mut game, "Shock", Some(Target::Card(creature)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let trigger = game.state.stack.last().unwrap();
    assert_eq!(trigger.controller, opponent);
    assert_eq!(trigger.source.unwrap().object, exact_bearer);
    resolve(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(game.object_view(aura).zone, Zone::Graveyard);
    assert_eq!(
        game.state.players[opponent.index()].cards_drawn_this_turn,
        1
    );
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
}
