use crate::support::*;
use rustmage_core::{cards::*, engine::*};

#[test]
fn printed_bro_token_characteristics_and_draw_trigger() {
    let p = Player::P0;
    let mut game = scenario(p);
    for (id, kinds, subtype, size, color) in [
        (6968, 1, "Spirit", (2, 2), 2),
        (6969, 3, "Dryad", (1, 1), 16),
        (6970, 17, "Construct", (2, 2), 0),
        (6971, 17, "Golem", (0, 0), 0),
        (6973, 17, "Soldier", (1, 1), 0),
        (6974, 17, "Zombie", (3, 3), 0),
    ] {
        let factory = Card::from_catalogue_id(id);
        game.create_tokens(p, factory, 1, false);
        let token = game
            .controlled_token_ids(p)
            .find(|&obj| game.object_view(obj).card == factory)
            .unwrap();
        let view = game.object_view(token);
        assert_eq!(view.kinds, kinds, "{subtype}");
        assert!(view.has_subtype(subtype));
        assert_eq!(view.colors, color);
        assert_eq!(stats(&game, token), size);
        if subtype == "Dryad" {
            assert!(view.has_subtype("Forest"));
        }
        if subtype == "Spirit" {
            assert!(view.keywords.contains(Keywords::VIGILANCE));
        }
    }
    let spirit = game
        .controlled_token_ids(p)
        .find(|&id| game.has_subtype(id, "Spirit"))
        .unwrap();
    game.draw(p.other());
    game.prepare_triggers();
    assert_eq!(stats(&game, spirit), (2, 2));
    game.draw(p);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(stats(&game, spirit), (3, 3));
}

#[test]
fn bro_powerstone_funds_an_artifact_and_rejects_a_nonartifact() {
    let p = Player::P0;
    let mut game = scenario(p);
    game.create_tokens(p, Card::from_catalogue_id(6972), 1, false);
    let stone = game.controlled_token_ids(p).next().unwrap();
    assert_eq!(game.object_view(stone).kinds, 16);
    assert!(game.has_subtype(stone, "Powerstone"));
    game.state.players[p.index()].mana = [0; 6];
    choose(
        &mut game,
        |a| matches!(a, Action::ActivateMana {card, ..} if *card==stone),
    );
    let artifact = put(&mut game, p, "Gingerbrute", Zone::Hand);
    let nonartifact = put(&mut game, p, "Grizzly Bears", Zone::Hand);
    game.state.players[p.index()].mana[4] = 1;
    assert!(
        !game
            .legal_actions()
            .contains(&Action::AnnounceCast { card: nonartifact })
    );
    cast(&mut game, artifact, None);
    settle(&mut game);
    assert_eq!(game.object_view(artifact).zone, Zone::Battlefield);
}

#[test]
fn each_command_zone_emblem_pumps_its_artifact_creatures_and_discounts_its_artifact_spells() {
    let emblem = Card::from_catalogue_id(6975);
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    let own = put(&mut game, player, "Gingerbrute", Zone::Battlefield);
    let enemy = put(&mut game, other, "Gingerbrute", Zone::Battlefield);
    let bear = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    for number in 0..=2 {
        if number != 0 {
            game.create_emblem(player, emblem);
        }
        let mut branch = game.clone();
        assert_eq!(stats(&branch, own), (1 + number, 1 + number));
        assert_eq!(stats(&branch, enemy), (1, 1));
        assert_eq!(stats(&branch, bear), (2, 2));
        branch.state.players[player.index()].mana = [0, 0, 0, 0, 0, (2 - number) as u32];
        let artifact = put(&mut branch, player, "Goldvein Pick", Zone::Hand);
        cast(&mut branch, artifact, None);
        assert_eq!(
            branch.state.stack[0].cast.unwrap().mana_spent(),
            (2 - number) as u64
        );
    }
}
