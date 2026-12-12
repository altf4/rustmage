use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const MANA: [u32; 6] = [0, 0, 0, 0, 2, 0];
#[test]
fn opposing_aura_starts_and_stops_funding_its_vehicles_controller_as_creature_type_changes() {
    let player = Player::P0;
    let mut game = scenario(player);
    let vehicle = put(&mut game, player, "Broadcast Rambler", Zone::Battlefield);
    let pilot = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut game, player, "Bear Cub", Zone::Hand);
    let aura = put(
        &mut game,
        player.other(),
        "Careful Cultivation",
        Zone::Battlefield,
    );
    game.state.objects[aura as usize].attached_to = Some(game.object_ref(vehicle));
    game.state.players[player.index()].mana = [0; 6];
    let tap = Action::TapGrantedMana {
        card: vehicle,
        grantor: game.object_ref(aura),
        production: MANA,
    };
    let cast_spell = Action::AnnounceCast { card: spell };
    reject(&mut game, tap.clone());
    reject(&mut game, cast_spell.clone());
    act(
        &mut game,
        Action::AnnounceActivate {
            card: vehicle,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    let pilot = game.object_ref(pilot);
    act(&mut game, Action::ChooseCrewer { object: pilot });
    act(&mut game, Action::FinishCrew);
    settle(&mut game);
    assert!(game.legal_actions().contains(&tap));
    assert!(game.keywords(vehicle).contains(Keywords::REACH));
    let checkpoint = game.snapshot();
    let mut expired = game.clone();
    expired.finish_cleanup();
    assert!(!expired.is_creature(vehicle));
    reject(&mut expired, tap.clone());
    act(&mut game, cast_spell);
    let index = game.legal_actions().iter().position(|a| a == &tap).unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, tap);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.state.players[player.index()].mana, MANA);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Battlefield);
    game.restore(&checkpoint).unwrap();
    assert!(!game.object_view(vehicle).tapped);
}
