use crate::support::*;
use rustmage as _;
use rustmage_core::engine::*;

#[test]
fn outrageous_robbery_offers_a_cast_fundable_by_off_color_lands() {
    let p = Player::P0;
    let mut game = scenario(p);
    let robbery = put(&mut game, p, "Outrageous Robbery", Zone::Hand);
    let angel = put(&mut game, p.other(), "Serra Angel", Zone::Library);
    let lands: Vec<_> = (0..5)
        .map(|_| put(&mut game, p, "Island", Zone::Battlefield))
        .collect();
    game.state.players[p.index()].mana = [0, 0, 3, 0, 0, 0];

    act(&mut game, Action::AnnounceCast { card: robbery });
    act(&mut game, Action::ChooseX { value: 1 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(angel).zone, Zone::Exile);
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);

    cast_with_untapped_islands(game, p, angel, lands);
}

#[test]
fn threshold_linked_exile_is_also_fundable_by_off_color_lands() {
    let p = Player::P0;
    let mut game = scenario(p);
    let (angel, lands) = threshold_linked_angel(&mut game, p);
    cast_with_untapped_islands(game, p, angel, lands);
}

fn cast_with_untapped_islands(mut game: Game, p: Player, angel: CardId, lands: Vec<CardId>) {
    let announce = Action::AnnounceExile { card: angel };
    assert!(lands.iter().all(|id| !game.object_view(*id).tapped));
    let mut four_islands = game.clone();
    four_islands.state.objects[lands[0] as usize].tapped = true;
    reject(&mut four_islands, announce.clone());

    act(&mut game, announce);
    for land in lands {
        act(&mut game, Action::TapMana { card: land });
    }
    assert_eq!(game.state.players[p.index()].mana, [0, 5, 0, 0, 0, 0]);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(angel).zone, Zone::Battlefield);
    assert_eq!(game.object_view(angel).controller, p);
}
