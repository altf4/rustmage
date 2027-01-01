//! Revealing, exiling, drawing and replacing draws make distinct public promises.
use crate::{
    forks::{aim, branch},
    support::*,
};
use Player::{P0 as P, P1 as Q};
use rustmage_core::{cards::*, engine::*};

fn resolve(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

#[test]
fn arbiter_reveals_only_on_untap_and_constellation_sees_the_new_enchantment() {
    for (name, kind) in [
        ("Gorgon's Head", ARTIFACT_KIND),
        ("Bear Cub", CREATURE_KIND),
        ("Island", LAND_KIND),
        ("Shock", 0),
    ] {
        let mut g = scenario(P);
        let sphinx = put(&mut g, P, "Arbiter of the Ideal", Zone::Battlefield);
        assert_eq!(stats(&g, sphinx), (4, 5));
        assert!(g.keywords(sphinx).contains(Keywords::FLYING));
        let champion = put(&mut g, P, "Setessan Champion", Zone::Battlefield);
        let top = put(&mut g, P, name, Zone::Library);
        for tapped in [false, true] {
            g.state.objects[sphinx as usize].tapped = tapped;
            let trick = put(&mut g, P, "Crypsis", Zone::Hand);
            cast(&mut g, trick, Some(Target::Card(sphinx)));
            resolve(&mut g);
            assert_eq!(g.state.stack.len(), usize::from(tapped));
            assert!(g.observe(Q).known_library_top[0].is_none());
        }
        g.move_object(sphinx, Zone::Graveyard);
        resolve(&mut g);
        let accept = Action::ChooseOptional { accept: true };
        assert_eq!(g.legal_actions().contains(&accept), kind != 0);
        for who in [P, Q] {
            assert_eq!(
                g.observe(who).known_library_top[0].unwrap().card.name(),
                name
            );
        }
        if kind == 0 {
            assert_eq!(g.object_view(top).zone, Zone::Library);
            continue;
        }
        let mut declined = g.clone();
        branch(&mut declined, Action::ChooseOptional { accept: false });
        assert_eq!(declined.object_view(top).zone, Zone::Library);
        assert!(declined.state.stack.is_empty());
        branch(&mut g, accept);
        assert_eq!(g.object_view(top).zone, Zone::Battlefield);
        assert_eq!(g.counter_count(top, CounterKind::Manifestation), 1);
        assert_eq!(
            g.object_view(top).kinds & (kind | ENCHANTMENT_KIND),
            kind | ENCHANTMENT_KIND
        );
        assert!(!g.object_view(top).entered_from_cast_spell);
        g.set_counters(top, Counters::default());
        assert_ne!(g.object_view(top).kinds & ENCHANTMENT_KIND, 0);
        settle(&mut g);
        assert_eq!(g.counter_count(champion, CounterKind::PlusOne), 1);
        assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    }
}

#[test]
fn mindreaver_links_each_heroic_exile_to_its_own_counter_ability() {
    for player in [P, Q] {
        let mut g = scenario(P);
        let mage = put(&mut g, P, "Mindreaver", Zone::Battlefield);
        let other = put(&mut g, P, "Mindreaver", Zone::Battlefield);
        let name = put(&mut g, player, "Shock", Zone::Library);
        let spell = put(&mut g, P, "Crypsis", Zone::Hand);
        let before = g.state.players[player.index()].library.len();
        cast(&mut g, spell, Some(Target::Card(mage)));
        aim(&mut g, Target::Player(player));
        resolve(&mut g);
        assert_eq!(g.object_view(spell).zone, Zone::Stack);
        assert_eq!(g.state.players[player.index()].library.len(), before - 3);
        assert_eq!(g.object_view(name).zone, Zone::Exile);
        let activate = |card| Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        };
        reject(&mut g, activate(mage));
        let shock = put(&mut g, P, "Shock", Zone::Hand);
        cast(&mut g, shock, Some(Target::Player(Q)));
        reject(&mut g, activate(other));
        let mut short = g.clone();
        short.state.players[0].mana = [1; 6];
        reject(&mut short, activate(mage));
        let before = g.state.players[0].mana.iter().sum::<u32>();
        branch(&mut g, activate(mage));
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Spell(spell),
            },
        );
        aim(&mut g, Target::Spell(shock));
        pay(&mut g);
        assert_eq!(g.object_view(mage).zone, Zone::Graveyard);
        assert_eq!(g.state.players[0].mana.iter().sum::<u32>(), before - 2);
        let mut stale = g.clone();
        stale.move_object(name, Zone::Hand);
        resolve(&mut stale);
        assert_eq!(stale.object_view(shock).zone, Zone::Stack);
        settle(&mut g);
        assert_eq!(g.object_view(shock).zone, Zone::Graveyard);
        assert_eq!(g.state.players[1].life, 20);
    }
}
#[test]
fn spirit_tracks_draws_separately_even_before_it_enters_and_releases_both_players() {
    let mut g = scenario(P);
    g.draw(Q);
    let spirit = put(&mut g, P, "Spirit of the Labyrinth", Zone::Hand);
    cast(&mut g, spirit, None);
    settle(&mut g);
    assert_eq!(stats(&g, spirit), (3, 1));
    assert_ne!(g.object_view(spirit).kinds & ENCHANTMENT_KIND, 0);
    let divination = put(&mut g, P, "Divination", Zone::Hand);
    cast(&mut g, divination, None);
    settle(&mut g);
    g.draw(Q);
    for player in &g.state.players {
        assert_eq!(player.cards_drawn_this_turn, 1);
        assert_eq!(player.library.len(), 7);
    }
    let mut next = g.clone();
    next.state.step = Step::End;
    next.give_priority();
    resolve(&mut next);
    assert_ne!(next.state.turn, g.state.turn);
    assert!(!next.draws_prohibited(P));
    g.move_object(spirit, Zone::Exile);
    for player in [P, Q] {
        g.draw(player);
        assert_eq!(g.state.players[player.index()].cards_drawn_this_turn, 2);
    }
}

#[test]
fn a_replaced_draw_leaves_the_spirits_one_draw_available() {
    let mut g = scenario(P);
    put(&mut g, Q, "Spirit of the Labyrinth", Zone::Battlefield);
    let lich = put(&mut g, P, "Underrealm Lich", Zone::Battlefield);
    let top = put(&mut g, P, "Shock", Zone::Library);
    let spell = put(&mut g, P, "Sanguimancy", Zone::Hand);
    cast(&mut g, spell, None);
    resolve(&mut g);
    assert!(g.observe(Q).library_selection.is_none());
    branch(&mut g, Action::SelectLibrary { card: top });
    settle(&mut g);
    assert_eq!(g.object_view(top).zone, Zone::Hand);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
    g.move_object(lich, Zone::Exile);
    g.draw(P);
    g.draw(P);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
}
