//! M20 reprints share the admitted rules of the exact same Oracle identity.
use rustmage::Card;
use serde_json::Value;

#[test]
fn core_set_2020_reprints_share_every_pinned_oracle_identity() {
    const SET: &str = include_str!("../data/sets/m20.json");
    const AUDIT: &str = include_str!("../data/audits/m20.json");
    let set: Value = serde_json::from_str(SET).unwrap();
    let audit: Value = serde_json::from_str(AUDIT).unwrap();
    let set_cards = set["cards"].as_array().unwrap();
    assert_eq!(set_cards.len(), 329);
    let reprints = audit["reprints"].as_array().unwrap();
    assert_eq!(reprints.len(), 65);
    for reprint in reprints {
        let name = reprint["name"].as_str().unwrap();
        let id = reprint["catalogue_id"].as_u64().unwrap() as usize;
        let oracle = reprint["oracle_id"].as_str().unwrap();
        let member = set_cards.iter().find(|row| row["name"] == name).unwrap();
        assert_eq!(member["oracle_id"], oracle, "{name}");
        assert_eq!(member["facts_sha256"], reprint["facts_sha256"], "{name}");
        let card = Card::from_name(name).unwrap_or_else(|| panic!("missing reprint {name}"));
        assert_eq!(card.index(), id, "{name}");
        assert_eq!(card.info().oracle_id, Some(oracle), "{name}");
        assert!(card.is_supported(), "reprint {name} is gated");
    }
}

#[test]
fn cryptic_caves_counts_itself_and_draws_only_when_the_activation_is_paid() {
    use crate::support::*;
    use rustmage_core::{cards::*, engine::*};

    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Cryptic Caves", Zone::Battlefield);
    let top = put(&mut game, player, "Bear Cub", Zone::Library);
    for _ in 0..3 {
        put(&mut game, player, "Island", Zone::Battlefield);
    }
    let draw = |action: &Action| {
        matches!(action,
        Action::Activate { card, ability: 1, .. }
        | Action::AnnounceActivate { card, ability: 1, .. } if *card == source)
    };
    assert!(!game.legal_actions().iter().any(draw));
    let mut colorless = game.clone();
    act(
        &mut colorless,
        Action::ActivateMana {
            card: source,
            ability: 0,
            payment: [0; 6],
            counter_payment: Counters::default(),
            production: [0, 0, 0, 0, 0, 1],
        },
    );
    assert!(colorless.object_view(source).tapped);
    assert_eq!(colorless.state.players[player.index()].mana[5], 9);
    put(&mut game, player, "Island", Zone::Battlefield);
    choose(&mut game, draw);
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    assert_eq!(game.object_view(top).zone, Zone::Library);
    settle(&mut game);
    assert_eq!(game.object_view(top).zone, Zone::Hand);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
}

#[test]
fn meteor_golem_can_destroy_an_opposing_nonland_permanent() {
    use crate::support::*;
    use rustmage_core::engine::*;

    let player = Player::P0;
    let mut game = scenario(player);
    let golem = put(&mut game, player, "Meteor Golem", Zone::Hand);
    let own = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let land = put(&mut game, player.other(), "Island", Zone::Battlefield);
    let target = put(&mut game, player.other(), "Short Bow", Zone::Battlefield);
    cast(&mut game, golem, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    for forbidden in [own, land, golem] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(forbidden),
            },
        );
    }
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(target).zone, Zone::Graveyard);
    assert_eq!(game.object_view(own).zone, Zone::Battlefield);
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
}
