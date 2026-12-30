use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

#[test]
fn evolving_wilds_sacrifices_before_its_private_basic_land_search() {
    let p = Player::P0;
    let mut g = scenario(p);
    let land = put(&mut g, p, "Evolving Wilds", Zone::Battlefield);
    let target = put(&mut g, p, "Swamp", Zone::Library);
    let invalid = put(&mut g, p, "Haunted Ridge", Zone::Library);
    act(
        &mut g,
        Action::Activate {
            card: land,
            ability: 0,
            target: None,
            payment: [0; 6],
            counter_payment: Counters::default(),
        },
    );
    assert_eq!(g.object_view(land).zone, Zone::Graveyard);
    pass_pair(&mut g);
    assert!(g.observe(p.other()).search_choice.is_none());
    reject(&mut g, Action::ChooseSearch { card: invalid });
    let mut skip = g.clone();
    act(&mut skip, Action::FinishSearch);
    assert_eq!(skip.object_view(target).zone, Zone::Library);
    act(&mut g, Action::ChooseSearch { card: target });
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(&mut g, Action::FinishSearch);
    }
    settle(&mut g);
    assert!(g.on_battlefield(target) && g.object_view(target).tapped);
}

#[test]
fn charmed_sleep_skips_ordinary_untap_but_does_not_prevent_an_effect() {
    for name in [
        "Charmed Sleep",
        "Starlight Snare",
        "Claustrophobia",
        "Containment Protocol",
    ] {
        let player = Player::P0;
        let mut game = scenario(player);
        let target = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let aura = put(&mut game, player, name, Zone::Hand);
        cast(&mut game, aura, Some(Target::Card(target)));
        settle(&mut game);
        assert!(game.object_view(target).tapped);
        game.finish_cleanup();
        game.finish_cleanup();
        assert!(game.object_view(target).tapped);
        game.state.players[player.index()].mana = [0, 1, 0, 0, 0, 0];
        let trick = put(&mut game, player, "Shore Up", Zone::Hand);
        cast(&mut game, trick, Some(Target::Card(target)));
        settle(&mut game);
        assert!(!game.object_view(target).tapped);
        assert_eq!(game.object_view(aura).zone, Zone::Battlefield);
    }
}

#[test]
fn each_basic_taps_for_its_color_and_the_creature_reprints_apply_their_actual_effects() {
    for p in [Player::P0, Player::P1] {
        for (index, name) in ["Plains", "Island", "Swamp", "Mountain", "Forest"]
            .into_iter()
            .enumerate()
        {
            let mut g = scenario(p);
            let land = put(&mut g, p, name, Zone::Hand);
            act(&mut g, Action::PlayLand { card: land });
            g.state.players[p.index()].mana = [0; 6];
            act(&mut g, Action::TapMana { card: land });
            let mut expected = [0; 6];
            expected[index] = 1;
            assert_eq!(g.state.players[p.index()].mana, expected);
            assert!(g.object_view(land).tapped);
        }
        let mut g = scenario(p);
        let vampire = put(&mut g, p, "Vampire Spawn", Zone::Hand);
        cast(&mut g, vampire, None);
        settle(&mut g);
        assert_eq!(stats(&g, vampire), (2, 3));
        assert_eq!(g.state.players[p.index()].life, 22);
        assert_eq!(g.state.players[p.other().index()].life, 18);
        let flyer = put(&mut g, p.other(), "Healer's Hawk", Zone::Battlefield);
        let plummet = put(&mut g, p, "Plummet", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card: plummet });
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(vampire),
            },
        );
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(flyer),
            },
        );
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.object_view(flyer).zone, Zone::Graveyard);
    }
}
