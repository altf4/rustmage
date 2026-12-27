//! Rivals land reprints and the Dinosaur reveal cost.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const PLAYER: Player = Player::P0;

fn search_tapped_land(game: &mut Game, land: CardId) {
    act(game, Action::Pass);
    act(game, Action::Pass);
    let choice = game.observe(PLAYER).search_choice.unwrap();
    assert!(choice.cards.iter().any(|object| object.id == land));
    assert!(game.observe(PLAYER.other()).search_choice.is_none());
    act(game, Action::ChooseSearch { card: land });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(game, Action::FinishSearch);
    }
    settle(game);
    let chosen = game.object_view(land);
    assert_eq!(chosen.zone, Zone::Battlefield);
    assert!(chosen.tapped);
}

#[test]
fn thunderherd_migration_reveals_a_hand_dinosaur_or_pays_an_extra_generic() {
    let mut game = scenario(PLAYER);
    let migration = put(&mut game, PLAYER, "Thunderherd Migration", Zone::Hand);
    let land = put(&mut game, PLAYER, "Island", Zone::Library);
    let hidden = put(&mut game, PLAYER, "Grizzly Bears", Zone::Hand);
    put(&mut game, PLAYER, "Colossal Dreadmaw", Zone::Battlefield);
    let base = [0, 0, 0, 0, 1, 1];
    let announcement = Action::AnnounceCast { card: migration };
    game.state.players[PLAYER.index()].mana = base;
    reject(&mut game, announcement.clone());

    let mut pay_extra = game.clone();
    let total = [0, 0, 0, 0, 1, 2];
    pay_extra.state.players[PLAYER.index()].mana = total;
    act(&mut pay_extra, announcement.clone());
    act(&mut pay_extra, Action::ChooseCastBehold { pay: false });
    act(&mut pay_extra, Action::PayCosts { payment: total });
    assert!(pay_extra.observe(PLAYER.other()).known_hand.is_empty());
    search_tapped_land(&mut pay_extra, land);

    let dinosaur = put(&mut game, PLAYER, "Firdoch Core", Zone::Hand);
    let exact = game.object_ref(dinosaur);
    act(&mut game, announcement);
    act(&mut game, Action::ChooseCastBehold { pay: true });
    act(&mut game, Action::PayCosts { payment: base });
    choose(&mut game, |action| {
        matches!(action, Action::ChooseCastCost { .. })
    });
    assert_eq!(
        game.observe(PLAYER).behold_cost.unwrap().candidates,
        [exact]
    );
    assert!(game.observe(PLAYER.other()).behold_cost.is_none());
    let other = game.object_ref(hidden);
    reject(&mut game, Action::ChooseBeholdCost { object: other });
    act(&mut game, Action::ChooseBeholdCost { object: exact });
    assert_eq!(game.observe(PLAYER.other()).known_hand, [exact]);
    assert_eq!(game.object_view(dinosaur).zone, Zone::Hand);
    search_tapped_land(&mut game, land);
}

#[test]
fn canonical_rivals_dual_lands_enter_tapped_and_offer_both_of_their_colors() {
    for (name, colors) in [
        ("Cinder Barrens", [2, 3]),
        ("Forsaken Sanctuary", [0, 2]),
        ("Foul Orchard", [2, 4]),
        ("Highland Lake", [1, 3]),
        ("Stone Quarry", [3, 0]),
        ("Woodland Stream", [4, 1]),
    ] {
        let mut game = scenario(PLAYER);
        let land = put(&mut game, PLAYER, name, Zone::Hand);
        act(&mut game, Action::PlayLand { card: land });
        assert!(game.object_view(land).tapped, "{name}");
        assert!(!game.legal_actions().iter().any(|action| {
            matches!(action, Action::ActivateMana { card, .. } if *card == land)
        }));
        game.untap_objects(&[land], untap_rules::UntapCause::Effect);
        for color in colors {
            let mut branch = game.clone();
            branch.state.players[PLAYER.index()].mana = [0; 6];
            let mut expected = [0; 6];
            expected[color] = 1;
            choose(
                &mut branch,
                |action| matches!(action, Action::ActivateMana { card, production, .. } if *card == land && *production == expected),
            );
            assert_eq!(
                branch.state.players[PLAYER.index()].mana,
                expected,
                "{name}"
            );
            assert!(branch.object_view(land).tapped);
        }
    }
}

#[test]
fn canonical_rivals_basic_lands_enter_untapped_and_produce_their_color() {
    for (color, name) in ["Plains", "Island", "Swamp", "Mountain", "Forest"]
        .into_iter()
        .enumerate()
    {
        let mut game = scenario(PLAYER);
        let land = put(&mut game, PLAYER, name, Zone::Hand);
        game.state.players[PLAYER.index()].mana = [0; 6];
        act(&mut game, Action::PlayLand { card: land });
        assert!(!game.object_view(land).tapped, "{name}");
        act(&mut game, Action::TapMana { card: land });
        let mut expected = [0; 6];
        expected[color] = 1;
        assert_eq!(game.state.players[PLAYER.index()].mana, expected, "{name}");
    }
}

#[test]
fn canonical_thrashing_brontodon_sacrifices_for_either_target_type() {
    for name in ["Manifold Key", "Garruk's Uprising"] {
        let mut game = scenario(PLAYER);
        let dinosaur = put(&mut game, PLAYER, "Thrashing Brontodon", Zone::Battlefield);
        let target = put(&mut game, PLAYER.other(), name, Zone::Battlefield);
        let bounce = put(&mut game, PLAYER.other(), "Disperse", Zone::Hand);
        act(
            &mut game,
            Action::AnnounceActivate {
                card: dinosaur,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        pay(&mut game);
        assert_eq!(game.object_view(dinosaur).zone, Zone::Graveyard);
        let mut escapes = game.clone();
        act(&mut escapes, Action::Pass);
        cast(&mut escapes, bounce, Some(Target::Card(target)));
        settle(&mut escapes);
        assert_eq!(escapes.object_view(target).zone, Zone::Hand);
        assert_eq!(escapes.object_view(dinosaur).zone, Zone::Graveyard);
        settle(&mut game);
        assert_eq!(game.object_view(target).zone, Zone::Graveyard);
    }
}
