use rustmage as _;
use rustmage_core::{cards::*, engine::*};

mod support;
use support::*;

#[path = "khm_cards_remaining/artifacts.rs"]
mod artifacts;
#[path = "khm_cards_remaining/land_choices.rs"]
mod land_choices;
#[path = "khm_cards_remaining/lands.rs"]
mod lands;
#[path = "khm_cards_remaining/starter.rs"]
mod starter;

#[test]
fn every_snow_covered_basic_enters_untapped_and_produces_its_subtypes_snow_mana() {
    let p = Player::P0;
    for (color, kind) in ["Plains", "Island", "Swamp", "Mountain", "Forest"]
        .into_iter()
        .enumerate()
    {
        let definition = Card::from_name(&format!("Snow-Covered {kind}")).unwrap();
        assert!(definition.is_basic_land() && definition.is_snow());
        let mut game = scenario(p);
        game.state.players[p.index()].mana = [0; 6];
        let land = spawn(&mut game, p, definition, Zone::Hand);
        act(&mut game, Action::PlayLand { card: land });
        let object = game.object_view(land);
        assert!(object.snow && object.has_subtype(kind) && !object.tapped);
        assert_eq!(object.zone, Zone::Battlefield);

        let action = Action::TapMana { card: land };
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == action)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(p, indexed.revision(), index).unwrap();
        act(&mut game, action);
        assert_eq!(indexed.snapshot(), game.snapshot());
        let mut amount = [0; 6];
        amount[color] = 1;
        assert_eq!(game.state.players[p.index()].mana, amount);
        assert!(
            game.observe(p)
                .mana_lots
                .iter()
                .any(|lot| { lot.player == p && lot.snow_source && lot.amounts == amount })
        );
    }
}

fn land_mana_for(game: &mut Game, land: CardId, color: usize, snow: bool) {
    let player = game.actor().unwrap();
    let mut expected = [0; 6];
    expected[color] = 1;
    let primary = ["Plains", "Island", "Swamp", "Mountain", "Forest"]
        .iter()
        .position(|kind| game.object_view(land).has_subtype(kind));
    choose(game, |action| match action {
        Action::TapMana { card } => *card == land && primary == Some(color),
        Action::TapGrantedMana {
            card, production, ..
        }
        | Action::ActivateMana {
            card, production, ..
        } => *card == land && *production == expected,
        _ => false,
    });
    assert_eq!(game.state.players[player.index()].mana, expected);
    assert!(game.object_view(land).tapped);
    assert_eq!(
        game.observe(player)
            .mana_lots
            .iter()
            .any(|lot| { lot.player == player && lot.snow_source && lot.amounts == expected }),
        snow
    );
}

#[test]
fn each_snow_dual_enters_tapped_and_can_produce_either_subtype_color() {
    let p = Player::P1;
    let basic_types = ["Plains", "Island", "Swamp", "Mountain", "Forest"];
    for (name, first, second) in [
        ("Alpine Meadow", 0, 3),
        ("Arctic Treeline", 0, 4),
        ("Glacial Floodplain", 0, 1),
        ("Highland Forest", 3, 4),
        ("Ice Tunnel", 1, 2),
        ("Rimewood Falls", 1, 4),
        ("Snowfield Sinkhole", 0, 2),
        ("Sulfurous Mire", 2, 3),
        ("Volatile Fjord", 1, 3),
        ("Woodland Chasm", 2, 4),
    ] {
        let mut game = scenario(p);
        game.state.players[p.index()].mana = [0; 6];
        let land = put(&mut game, p, name, Zone::Hand);
        act(&mut game, Action::PlayLand { card: land });
        let object = game.object_view(land);
        assert!(object.snow && object.tapped && !object.card.is_basic_land());
        assert!(object.has_subtype(basic_types[first]) && object.has_subtype(basic_types[second]));
        assert_eq!(object.zone, Zone::Battlefield);
        reject(&mut game, Action::TapMana { card: land });

        game.state.objects[land as usize].tapped = false;
        for color in [first, second] {
            land_mana_for(&mut game.clone(), land, color, true);
        }
    }
}

#[test]
fn each_pathway_can_play_either_land_face_and_produce_that_faces_mana() {
    let p = Player::P0;
    for (front, front_color, back, back_color) in [
        ("Barkchannel Pathway", 4, "Tidechannel Pathway", 1),
        ("Blightstep Pathway", 2, "Searstep Pathway", 3),
        ("Darkbore Pathway", 2, "Slitherbore Pathway", 4),
        ("Hengegate Pathway", 0, "Mistgate Pathway", 1),
    ] {
        let mut root = scenario(p);
        root.state.players[p.index()].mana = [0; 6];
        let definition = Card::from_name(front).unwrap();
        let land = spawn(&mut root, p, definition, Zone::Hand);
        let second = put(&mut root, p, "Plains", Zone::Hand);
        reject(&mut root, Action::AnnounceBack { card: land });
        for (name, color, action) in [
            (front, front_color, Action::PlayLand { card: land }),
            (back, back_color, Action::PlayLandBack { card: land }),
        ] {
            let mut game = root.clone();
            let index = game
                .legal_actions()
                .iter()
                .position(|a| *a == action)
                .unwrap();
            let mut indexed = game.clone();
            indexed.apply_index(p, indexed.revision(), index).unwrap();
            act(&mut game, action);
            assert_eq!(indexed.snapshot(), game.snapshot());
            let object = game.object_view(land);
            assert_eq!((object.name, object.zone), (name, Zone::Battlefield));
            assert!(!object.tapped && !object.snow && !object.card.is_basic_land());
            reject(&mut game, Action::PlayLand { card: second });
            let available = game
                .legal_actions()
                .iter()
                .filter(|a| matches!(a, Action::ActivateMana { card, .. } if *card == land))
                .count();
            assert_eq!(available, 1);
            land_mana_for(&mut game, land, color, false);
            game.move_object(land, Zone::Hand);
            assert_eq!(game.object_view(land).name, front);
        }
    }
}
