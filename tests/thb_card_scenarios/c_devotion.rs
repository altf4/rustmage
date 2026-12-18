//! Devotion thresholds change continuously. One-shot effects sample on resolution.
use crate::support::*;
use crate::thb::{aim, branch};
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
fn resolve(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

#[test]
fn petitioner_huntmaster_and_design_sample_devotion_once_per_resolution() {
    let mut g = scenario(P);
    let life = g.state.players[P.index()].life;
    let own = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut g, P.other(), "Bear Cub", Zone::Battlefield);
    let petitioner = put(&mut g, P, "Setessan Petitioner", Zone::Hand);
    cast(&mut g, petitioner, None);
    resolve(&mut g);
    let mut gone = g.clone();
    gone.move_object(petitioner, Zone::Graveyard);
    settle(&mut gone);
    assert_eq!(gone.state.players[P.index()].life, life + 1);
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].life, life + 3);
    let huntmaster = put(&mut g, P, "Nylea's Huntmaster", Zone::Hand);
    cast(&mut g, huntmaster, None);
    resolve(&mut g);
    reject(&mut g, Action::FinishTargets);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    assert!(g.legal_actions().contains(&Action::ChooseTarget {
        target: Target::Card(huntmaster)
    }));
    aim(&mut g, Target::Card(own));
    g.move_object(petitioner, Zone::Exile);
    settle(&mut g);
    assert_eq!(stats(&g, own), (4, 2));
    let design = put(&mut g, P, "Klothys's Design", Zone::Hand);
    cast(&mut g, design, None);
    let altar = put(&mut g, P, "Altar of the Pantheon", Zone::Battlefield);
    settle(&mut g);
    g.move_object(altar, Zone::Graveyard);
    let late = put(&mut g, P, "Voracious Typhon", Zone::Battlefield);
    assert_eq!(stats(&g, late), (4, 4));
    assert_eq!(stats(&g, own), (7, 5));
    assert_eq!(stats(&g, huntmaster), (7, 6));
    assert_eq!(stats(&g, enemy), (2, 2));
    g.finish_cleanup();
    assert_eq!(stats(&g, own), (2, 2));
    assert_eq!(stats(&g, huntmaster), (4, 3));
}

#[test]
fn nylea_discounts_creatures_below_threshold_and_counts_her_own_symbol() {
    let mut g = scenario(P);
    let god = put(&mut g, P, "Nylea, Keen-Eyed", Zone::Hand);
    assert_eq!(g.object_view(god).kinds, 33);
    cast(&mut g, god, None);
    settle(&mut g);
    assert_eq!(g.object_view(god).kinds, 32);
    assert!(!g.has_subtype(god, "God"));
    assert!(g.keywords(god).contains(Keywords::INDESTRUCTIBLE));
    let gift = put(&mut g, P, "Gift of Strength", Zone::Hand);
    let bear = put(&mut g, P, "Grizzly Bears", Zone::Hand);
    let typhon = put(&mut g, P, "Voracious Typhon", Zone::Battlefield);
    g.state.players[P.index()].mana = [0, 0, 0, 0, 1, 0];
    reject(&mut g, Action::AnnounceCast { card: gift });
    cast(&mut g, bear, None);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    settle(&mut g);
    assert_eq!(g.object_view(god).kinds, 32);
    let altar = put(&mut g, P, "Altar of the Pantheon", Zone::Battlefield);
    assert_eq!(g.object_view(god).kinds, 33);
    assert!(g.has_subtype(god, "God"));
    assert_eq!(stats(&g, god), (5, 6));
    g.move_object(typhon, Zone::Exile);
    assert_eq!(g.object_view(god).kinds, 32);
    assert!(g.keywords(god).contains(Keywords::INDESTRUCTIBLE));
    assert_eq!(g.object_view(altar).zone, Zone::Battlefield);
}

#[test]
fn nylea_reveals_publicly_and_only_allows_declining_a_noncreature() {
    for (name, want) in [
        ("Bear Cub", Zone::Hand),
        ("Island", Zone::Library),
        ("Forest", Zone::Graveyard),
    ] {
        let mut g = scenario(P);
        let god = put(&mut g, P, "Nylea, Keen-Eyed", Zone::Battlefield);
        let top = put(&mut g, P, name, Zone::Library);
        g.state.players[P.index()].mana = [0, 0, 0, 0, 1, 2];
        branch(
            &mut g,
            Action::Activate {
                card: god,
                ability: 0,
                payment: [0, 0, 0, 0, 1, 2],
                counter_payment: Counters::default(),
                target: None,
            },
        );
        resolve(&mut g);
        let shown = g.observe(P.other()).library_selection.unwrap();
        assert!(shown.public);
        assert_eq!(shown.remaining, vec![g.object_view(top)]);
        if want == Zone::Hand {
            reject(&mut g, Action::FinishLibrarySelection);
            branch(&mut g, Action::SelectLibrary { card: top });
        } else {
            reject(&mut g, Action::SelectLibrary { card: top });
            act(&mut g, Action::FinishLibrarySelection);
            if want == Zone::Graveyard {
                branch(&mut g, Action::OrderLibraryBottom { card: top });
            }
        }
        if g.legal_actions().contains(&Action::FinishLibrarySelection) {
            branch(&mut g, Action::FinishLibrarySelection);
        }
        settle(&mut g);
        assert_eq!(g.object_view(top).zone, want);
        if want == Zone::Hand {
            assert!(g.observe(P.other()).known_hand.contains(&g.object_ref(top)));
        }
    }
}

#[test]
fn spinner_protects_both_spell_kinds_and_animates_only_own_lands() {
    let mut g = scenario(P);
    let spinner = put(&mut g, P, "Destiny Spinner", Zone::Battlefield);
    for (name, protected) in [
        ("Grizzly Bears", true),
        ("Doubling Season", true),
        ("Klothys's Design", false),
    ] {
        let mut copy = g.clone();
        let spell = put(&mut copy, P, name, Zone::Hand);
        cast(&mut copy, spell, None);
        let id = copy.state.stack.last().unwrap().id;
        assert_eq!(copy.counter_stack_item(id, false), !protected);
        if protected {
            copy.move_object(spinner, Zone::Exile);
            assert!(copy.counter_stack_item(id, false));
        }
    }
    let land = put(&mut g, P, "Forest", Zone::Battlefield);
    let enemy = put(&mut g, P.other(), "Island", Zone::Battlefield);
    put(&mut g, P.other(), "Doubling Season", Zone::Battlefield);
    g.state.players[P.index()].mana = [0, 0, 0, 0, 1, 3];
    branch(
        &mut g,
        Action::AnnounceActivate {
            card: spinner,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    for id in [enemy, spinner] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    aim(&mut g, Target::Card(land));
    pay(&mut g);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    let late = put(&mut g, P, "Doubling Season", Zone::Battlefield);
    settle(&mut g);
    g.move_object(late, Zone::Exile);
    assert_eq!(g.object_view(land).kinds, 3);
    assert_eq!(stats(&g, land), (2, 2));
    assert!(g.has_subtype(land, "Forest") && g.has_subtype(land, "Elemental"));
    assert!(
        g.keywords(land)
            .contains(Keywords::TRAMPLE.union(Keywords::HASTE))
    );
    g.finish_cleanup();
    assert_eq!(g.object_view(land).kinds, 2);
}
