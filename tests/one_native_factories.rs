use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn factory(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

#[test]
fn one_tokens_keep_their_copiable_characteristics() {
    let cases = [
        (
            "doublestrike-samurai",
            "Samurai Token",
            1,
            1,
            (2, 2),
            0,
            Keywords::DOUBLE_STRIKE,
        ),
        (
            "phyrexian-mite",
            "Phyrexian Mite Token",
            17,
            0,
            (1, 1),
            1,
            Keywords::CANT_BLOCK,
        ),
        ("red-rebel", "Rebel Token", 1, 8, (2, 2), 0, Keywords::NONE),
        (
            "red-phyrexian-horror",
            "Phyrexian Horror Token",
            1,
            8,
            (0, 1),
            0,
            Keywords::HASTE.union(Keywords::TRAMPLE),
        ),
        (
            "green-phyrexian-horror",
            "Phyrexian Horror Token",
            1,
            16,
            (5, 5),
            0,
            Keywords::NONE,
        ),
        (
            "phyrexian-beast-toxic",
            "Phyrexian Beast Token",
            1,
            16,
            (3, 3),
            1,
            Keywords::NONE,
        ),
        (
            "phyrexian-golem",
            "Phyrexian Golem Token",
            17,
            0,
            (3, 3),
            0,
            Keywords::NONE,
        ),
        (
            "the-hollow-sentinel",
            "The Hollow Sentinel",
            17,
            0,
            (3, 3),
            0,
            Keywords::NONE,
        ),
        (
            "drone",
            "Drone Token",
            17,
            0,
            (2, 2),
            0,
            Keywords::DEATHTOUCH,
        ),
    ];
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        for (key, name, kinds, colors, size, toxic, keywords) in cases {
            let recipe = factory(&format!("@token/one-{key}"));
            if key == "green-phyrexian-horror" {
                game.create_sized_token(player, recipe, 5);
            } else {
                game.create_tokens(player, recipe, 1, false);
            }
            let id = game
                .controlled_token_ids(player)
                .find(|&id| game.object_view(id).card == recipe)
                .unwrap();
            let object = game.object_view(id);
            assert!(object.is_token());
            assert_eq!(object.owner, player);
            assert_eq!(object.name, name);
            assert_eq!(object.kinds, kinds);
            assert_eq!(object.colors, colors);
            assert_eq!(stats(&game, id), size);
            assert_eq!(object.toxic, toxic);
            assert_eq!(object.keywords, keywords);
            assert_eq!(object.is_legendary(), name == "The Hollow Sentinel");
            let subtypes = if name == "The Hollow Sentinel" {
                "Phyrexian Golem"
            } else {
                name.strip_suffix(" Token").unwrap()
            };
            assert!(
                subtypes
                    .split(' ')
                    .all(|subtype| object.has_subtype(subtype))
            );
        }
    }
}

#[test]
fn one_drone_drains_on_exile_as_well_as_death() {
    let recipe = factory("@token/one-drone");
    for zone in [Zone::Exile, Zone::Graveyard] {
        let player = Player::P1;
        let mut game = scenario(player);
        game.create_tokens(player, recipe, 1, false);
        let drone = game.controlled_token_ids(player).next().unwrap();
        game.move_object(drone, zone);
        game.give_priority();
        game.prepare_triggers();
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 22);
        assert_eq!(game.state.players[player.other().index()].life, 18);
    }
}

#[test]
fn one_koth_emblem_only_triggers_for_its_controllers_mountain() {
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let forest = put(&mut game, player, "Forest", Zone::Hand);
        let mountain = put(&mut game, player, "Mountain", Zone::Hand);
        game.create_emblem(player, factory("@emblem/one-koth-fire-of-resistance"));
        let mut forest_branch = game.clone();
        act(&mut forest_branch, Action::PlayLand { card: forest });
        assert!(forest_branch.state.stack.is_empty());
        let mut opponent_branch = game.clone();
        let opponent = put(&mut opponent_branch, player.other(), "Mountain", Zone::Hand);
        opponent_branch.move_object(opponent, Zone::Battlefield);
        opponent_branch.give_priority();
        opponent_branch.prepare_triggers();
        assert!(opponent_branch.state.stack.is_empty());

        act(&mut game, Action::PlayLand { card: mountain });
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(player.other()),
            },
        );
        settle(&mut game);
        assert_eq!(game.state.players[player.other().index()].life, 16);
    }
}
