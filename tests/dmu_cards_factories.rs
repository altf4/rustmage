//! Compiled token recipes.
mod support;

use rustmage as _;
use rustmage_core::{cards::*, engine::*};
use support::*;

#[test]
fn five_token_recipes_match_their_types_colors_stats_and_keywords() {
    let player = Player::P1;
    let mut game = scenario(player);
    let expected = [
        (
            6976,
            "Bird Token",
            "Bird",
            4,
            (1, 1),
            Keywords::FLYING.union(Keywords::CANT_BLOCK),
        ),
        (
            6977,
            "Phyrexian Token",
            "Phyrexian",
            4,
            (2, 2),
            Keywords::NONE,
        ),
        (
            6978,
            "Elemental Token",
            "Elemental",
            8,
            (2, 1),
            Keywords::TRAMPLE.union(Keywords::HASTE),
        ),
        (
            6979,
            "Saproling Token",
            "Saproling",
            16,
            (1, 1),
            Keywords::NONE,
        ),
        (6980, "Ornithopter", "Thopter", 0, (0, 2), Keywords::FLYING),
    ];
    for (id, name, subtype, colors, base, keywords) in expected {
        let factory = Card::from_catalogue_id(id);
        game.create_tokens(player, factory, 1, false);
        let token = game
            .controlled_token_ids(player)
            .find(|&id| game.object_view(id).card == factory)
            .unwrap();
        let object = game.object_view(token);
        assert_eq!(object.name, name);
        assert!(object.is_token() && object.has_subtype(subtype));
        assert_eq!(object.colors, colors);
        assert_eq!(object.kinds, if name == "Ornithopter" { 1 | 16 } else { 1 });
        assert_eq!(stats(&game, token), base);
        assert_eq!(object.keywords, keywords);
    }
}
