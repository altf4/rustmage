use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

#[test]
fn mom_token_factories_preserve_each_characteristic_and_factory_identity() {
    let cases = [
        (
            "elemental-blue-red",
            "Elemental",
            10,
            (1, 1),
            Keywords::NONE,
        ),
        ("first-mate-ragavan", "Monkey", 8, (2, 1), Keywords::NONE),
        ("knight-vigilance", "Knight", 3, (2, 2), Keywords::VIGILANCE),
        ("kraken-trample", "Kraken", 2, (1, 1), Keywords::TRAMPLE),
        ("hydra-lifelink", "Hydra", 17, (3, 3), Keywords::LIFELINK),
        ("hydra-reach", "Hydra", 17, (3, 3), Keywords::REACH),
        (
            "phyrexian-saproling",
            "Phyrexian",
            16,
            (1, 1),
            Keywords::NONE,
        ),
        ("soldier-lifelink", "Soldier", 1, (1, 1), Keywords::LIFELINK),
    ];
    let p = Player::P0;
    let mut game = scenario(p);
    for (name, subtype, colors, size, keywords) in cases {
        let factory = named(&format!("@token/mom-{name}"));
        game.create_tokens(p, factory, 1, false);
        let id = game
            .controlled_token_ids(p)
            .find(|&id| game.object_view(id).card == factory)
            .unwrap();
        let view = game.object_view(id);
        assert!(view.has_subtype(subtype));
        assert_eq!(view.colors, colors);
        assert_eq!(stats(&game, id), size);
        assert_eq!(game.keywords(id), keywords);
        if name == "first-mate-ragavan" {
            assert_eq!(view.name, "First Mate Ragavan");
            assert!(view.has_subtype("Pirate") && view.is_legendary());
        }
    }
}

#[test]
fn mom_emblems_register_their_owned_graveyard_and_ward_effects() {
    let p = Player::P0;
    let mut game = scenario(p);
    let land = put(&mut game, p, "Forest", Zone::Graveyard);
    reject(&mut game, Action::PlayLand { card: land });
    game.create_emblem(p, named("@emblem/mom-wrenn-realmbreaker"));
    act(&mut game, Action::PlayLand { card: land });
    assert!(game.on_battlefield(land));

    let knight = put(&mut game, p, "Knight of Malice", Zone::Battlefield);
    game.create_emblem(p, named("@emblem/mom-teferi-akosa"));
    assert_eq!(stats(&game, knight), (3, 2));
    act(&mut game, Action::Pass);
    let removal = put(&mut game, p.other(), "Murder", Zone::Hand);
    cast(&mut game, removal, Some(Target::Card(knight)));
    assert_eq!(game.state.stack.len(), 2);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(&mut game, Action::DeclineResolutionMana);
    settle(&mut game);
    assert!(game.on_battlefield(knight));
    assert_eq!(game.object_view(removal).zone, Zone::Graveyard);
}
