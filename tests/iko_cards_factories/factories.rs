use crate::iko::{aim, branch};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn created(game: &Game, factory: Card) -> CardId {
    game.controlled_token_ids(P)
        .find(|&id| game.object_view(id).card == factory)
        .unwrap()
}

#[test]
fn the_fixed_creature_factories_include_three_reused_identities() {
    let mut g = scenario(P);
    for (index, types, color, size, keywords) in [
        (5252, "Cat", 1, 1, Keywords::LIFELINK),
        (10084, "Cat Bird", 1, 1, Keywords::FLYING),
        (5241, "Human Soldier", 1, 1, Keywords::NONE),
        (10085, "Kraken", 2, 8, Keywords::NONE),
        (10087, "Dinosaur", 8, 1, Keywords::HASTE),
        (5271, "Beast", 16, 3, Keywords::NONE),
    ] {
        let factory = Card::from_catalogue_id(index);
        g.create_tokens(P, factory, 1, false);
        let id = created(&g, factory);
        let view = g.object_view(id);
        assert_eq!(view.name(), format!("{types} Token"));
        assert_eq!(
            (view.kinds, view.colors, view.keywords),
            (1, color, keywords)
        );
        assert_eq!(stats(&g, id), (size, size));
        assert!(types.split_whitespace().all(|s| view.has_subtype(s)));
        assert!(!view.tapped);
    }
}

#[test]
fn variable_tokens_keep_independent_base_sizes_and_do_not_receive_counters() {
    for (name, types, color, keyword) in [
        ("@token/iko-shark", "Shark", 2, Keywords::FLYING),
        (
            "@token/iko-dinosaur-beast",
            "Dinosaur Beast",
            16,
            Keywords::TRAMPLE,
        ),
    ] {
        let mut g = scenario(P);
        let factory = Card::from_name(name).unwrap();
        g.create_sized_token(P, factory, 2);
        let first = created(&g, factory);
        g.create_sized_token(P, factory, 7);
        let second = g.controlled_token_ids(P).find(|&id| id != first).unwrap();
        for (id, size) in [(first, 2), (second, 7)] {
            let view = g.object_view(id);
            assert_eq!(view.name(), format!("{types} Token"));
            assert_eq!(
                (view.kinds, view.colors, view.keywords),
                (1, color, keyword)
            );
            assert!(types.split_whitespace().all(|s| view.has_subtype(s)));
            assert_eq!(stats(&g, id), (size, size));
            assert_eq!(g.counter_count(id, CounterKind::PlusOne), 0);
        }
    }
}

#[test]
fn feather_sacrifices_even_if_the_chosen_phoenix_changes_zones_in_response() {
    let mut g = scenario(P);
    let factory = Card::from_name("@token/iko-feather").unwrap();
    g.create_tokens(P, factory, 1, true);
    let feather = created(&g, factory);
    let view = g.object_view(feather);
    // CR 111.4. The creating effect specifies this token's entire name.
    assert_eq!(view.name(), "Feather");
    assert_eq!(view.card.identity(), "@token/iko-feather");
    assert_eq!((view.kinds, view.colors, view.tapped), (16, 8, true));
    let own = put(&mut g, P, "Phoenix Chick", Zone::Graveyard);
    let other = put(&mut g, Q, "Phoenix Chick", Zone::Graveyard);
    let bear = put(&mut g, P, "Bear Cub", Zone::Graveyard);
    let hidden = put(&mut g, P, "Phoenix Chick", Zone::Hand);
    let activate = Action::AnnounceActivate {
        card: feather,
        ability: 0,
        counter_payment: Counters::default(),
    };
    g.state.players[0].mana = [0; 6];
    reject(&mut g, activate.clone());
    g.state.players[0].mana[5] = 1;
    branch(&mut g, activate);
    for card in [other, bear, hidden] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    aim(&mut g, Target::Card(own));
    pay(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert!(!g.controlled_token_ids(P).any(|id| id == feather));
    assert_eq!(g.object_view(own).zone, Zone::Graveyard);
    let mut stale = g.clone();
    stale.move_object(own, Zone::Exile);
    stale.move_object(own, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(own).zone, Zone::Graveyard);
    settle(&mut g);
    let returned = g.object_view(own);
    assert_eq!(
        (returned.controller, returned.zone, returned.tapped),
        (P, Zone::Battlefield, true)
    );
}

#[test]
fn narset_emblem_targets_on_each_friendly_noncreature_cast_before_the_spell_resolves() {
    let mut g = scenario(P);
    g.create_emblem(
        P,
        Card::from_name("@emblem/iko-narset-of-the-ancient-way").unwrap(),
    );
    let bear = put(&mut g, P, "Bear Cub", Zone::Hand);
    cast(&mut g, bear, None);
    settle(&mut g);
    act(&mut g, Action::Pass);
    let shock = put(&mut g, Q, "Shock", Zone::Hand);
    cast(&mut g, shock, Some(Target::Player(P)));
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 18);

    let spell = put(&mut g, P, "Divination", Zone::Hand);
    let land = put(&mut g, Q, "Swamp", Zone::Battlefield);
    cast(&mut g, spell, None);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    aim(&mut g, Target::Card(bear));
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 2);

    let artifact = put(&mut g, P, "Gingerbrute", Zone::Hand);
    cast(&mut g, artifact, None);
    settle(&mut g);
    let second = put(&mut g, P, "Tormod's Crypt", Zone::Hand);
    cast(&mut g, second, None);
    aim(&mut g, Target::Player(Q));
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 18);
}
