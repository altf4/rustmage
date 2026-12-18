//! Mandatory, optional and private entry choices, plus live keyword changes.
use crate::support::*;
use crate::thb::{aim, branch};
use rustmage as _;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P1;

fn resolve(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

#[test]
fn scout_can_untap_an_opposing_creature_and_gift_lasts_only_this_turn() {
    let mut g = scenario(P);
    let target = put(&mut g, P.other(), "Grizzly Bears", Zone::Battlefield);
    g.state.objects[target as usize].tapped = true;
    let land = put(&mut g, P, "Forest", Zone::Battlefield);
    let scout = put(&mut g, P, "Hyrax Tower Scout", Zone::Hand);
    cast(&mut g, scout, None);
    resolve(&mut g);
    assert_eq!(stats(&g, scout), (3, 3));
    reject(&mut g, Action::FinishTargets);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    assert!(g.legal_actions().contains(&Action::ChooseTarget {
        target: Target::Card(scout)
    }));
    aim(&mut g, Target::Card(target));
    settle(&mut g);
    assert!(!g.object_view(target).tapped);
    let gift = put(&mut g, P, "Gift of Strength", Zone::Hand);
    branch(&mut g, Action::AnnounceCast { card: gift });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    aim(&mut g, Target::Card(target));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, target), (5, 5));
    assert!(g.keywords(target).contains(Keywords::REACH));
    g.finish_cleanup();
    assert_eq!(stats(&g, target), (2, 2));
    assert!(!g.keywords(target).contains(Keywords::REACH));
}

#[test]
fn trample_follows_control_and_repeal_goes_to_the_owners_bottom() {
    let mut g = scenario(P);
    let ally = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let foe = put(&mut g, P.other(), "Bear Cub", Zone::Battlefield);
    let beast = put(&mut g, P, "Nylea's Forerunner", Zone::Hand);
    cast(&mut g, beast, None);
    settle(&mut g);
    assert_eq!(stats(&g, beast), (5, 3));
    for (id, expected) in [(ally, true), (beast, true), (foe, false)] {
        assert_eq!(g.keywords(id).contains(Keywords::TRAMPLE), expected);
    }
    g.change_controller(g.object_ref(beast), P.other());
    assert!(g.keywords(foe).contains(Keywords::TRAMPLE));
    assert!(!g.keywords(ally).contains(Keywords::TRAMPLE));
    let repeal = put(&mut g, P, "Mystic Repeal", Zone::Hand);
    branch(&mut g, Action::AnnounceCast { card: repeal });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(foe),
        },
    );
    aim(&mut g, Target::Card(beast));
    pay(&mut g);
    let mut stale = g.clone();
    stale.move_object(beast, Zone::Exile);
    stale.move_object(beast, Zone::Battlefield);
    settle(&mut stale);
    assert_eq!(stale.object_view(beast).zone, Zone::Battlefield);
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].library.first(), Some(&beast));
    assert!(!g.keywords(foe).contains(Keywords::TRAMPLE));
}

#[test]
fn brawler_can_skip_the_fight_or_fight_an_opposing_hydra_without_combat_prevention() {
    let mut g = scenario(P);
    let ally = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let foe = put(&mut g, P.other(), "Ironscale Hydra", Zone::Battlefield);
    let brawler = put(&mut g, P, "Pheres-Band Brawler", Zone::Hand);
    cast(&mut g, brawler, None);
    resolve(&mut g);
    assert_eq!(stats(&g, brawler), (4, 4));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(ally),
        },
    );
    let mut decline = g.clone();
    branch(&mut decline, Action::FinishTargets);
    settle(&mut decline);
    assert_eq!(decline.object_view(brawler).damage, 0);
    assert_eq!(decline.object_view(foe).damage, 0);
    aim(&mut g, Target::Card(foe));
    let mut left = g.clone();
    left.move_object(brawler, Zone::Graveyard);
    settle(&mut left);
    assert_eq!(left.object_view(foe).damage, 0);
    settle(&mut g);
    assert_eq!(g.object_view(brawler).zone, Zone::Graveyard);
    assert_eq!(g.object_view(foe).damage, 4);
    assert_eq!(g.counter_count(foe, CounterKind::PlusOne), 0);
}

#[test]
fn familiar_flies_and_scries_exactly_one_private_card() {
    let mut g = scenario(P);
    let top = put(&mut g, P, "Swamp", Zone::Library);
    let bird = put(&mut g, P, "Thaumaturge's Familiar", Zone::Hand);
    cast(&mut g, bird, None);
    resolve(&mut g);
    assert_eq!(stats(&g, bird), (1, 3));
    assert!(g.keywords(bird).contains(Keywords::FLYING));
    resolve(&mut g);
    let choice = g.observe(P).library_choice.unwrap();
    assert_eq!(choice.remaining.len(), 1);
    assert_eq!(choice.remaining[0].id, top);
    assert!(g.observe(P.other()).library_choice.is_none());
    branch(
        &mut g,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Bottom,
        },
    );
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].library.first(), Some(&top));
}
