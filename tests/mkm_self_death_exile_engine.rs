use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const SELF_EXILE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        zone_replacement: Some(ZoneReplacementRule::ExileSelfCreatureDeath),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn self_death_exile_is_exact_and_only_active_on_the_battlefield() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &SELF_EXILE)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let creature = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut game, p, "Bear Cub", Zone::Battlefield);

    let mut dying = game.clone();
    dying.move_object(creature, Zone::Graveyard);
    dying.move_object(other, Zone::Graveyard);
    assert_eq!(dying.object_view(creature).zone, Zone::Exile);
    assert_eq!(dying.object_view(other).zone, Zone::Graveyard);

    let mut bouncing = game.clone();
    bouncing.move_object(creature, Zone::Hand);
    assert_eq!(bouncing.object_view(creature).zone, Zone::Hand);
    bouncing.move_object(creature, Zone::Graveyard);
    assert_eq!(bouncing.object_view(creature).zone, Zone::Graveyard);

    let aura = put(&mut game, p, "Witness Protection", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(creature)));
    settle(&mut game);
    game.move_object(creature, Zone::Graveyard);
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
}

#[test]
fn a_cast_can_sacrifice_a_creature_that_is_exiled_instead_of_dying() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &SELF_EXILE)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let creature = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut game, p, "Corrupted Conviction", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    let object = game.object_ref(creature);
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Exile);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 2);
}
