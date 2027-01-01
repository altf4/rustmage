use super::jou_strive_cards::*;
use crate::support::*;
use rustmage::PaidCastOrigin;
use rustmage_core::{cards::*, engine::*};

#[test]
fn a_thaumaturge_discounts_only_the_creature_among_consign_targets() {
    verify_cost(
        "Consign to Dust",
        "Glorious Anthem",
        [0, 0, 0, 0, 1, 2],
        [0, 0, 0, 0, 1, 2],
        false,
    );
    verify_cost(
        "Kiora's Dismissal",
        "Glorious Anthem",
        [0, 1, 0, 0, 0, 0],
        [0, 1, 0, 0, 0, 0],
        false,
    );
    let mut g = scenario(P);
    let mage = put(&mut g, P, "Battlefield Thaumaturge", Zone::Battlefield);
    let anthem = put(&mut g, Q, "Glorious Anthem", Zone::Battlefield);
    let ram = put(&mut g, P, "Nyx-Fleece Ram", Zone::Battlefield);
    let equipment = put(&mut g, Q, "Armory of Iroas", Zone::Battlefield);
    let mut bounce = g.clone();
    let spell = put(&mut bounce, P, "Kiora's Dismissal", Zone::Hand);
    bounce.state.players[P.index()].mana = [0, 2, 0, 0, 0, 0];
    act(&mut bounce, Action::AnnounceCast { card: spell });
    reject(&mut bounce, target(equipment));
    reject(&mut bounce, target(mage));
    act(&mut bounce, target(anthem));
    act(&mut bounce, target(ram));
    act(&mut bounce, Action::FinishTargets);
    pay(&mut bounce);
    settle(&mut bounce);
    for id in [anthem, ram] {
        assert_eq!(bounce.object_view(id).zone, Zone::Hand);
    }
    assert!(bounce.on_battlefield(equipment));
    let dust = put(&mut g, P, "Consign to Dust", Zone::Hand);
    g.state.players[P.index()].mana = [0, 0, 0, 0, 3, 5];
    act(&mut g, Action::AnnounceCast { card: dust });
    reject(&mut g, target(mage));
    act(&mut g, target(equipment));
    act(&mut g, target(anthem));
    act(&mut g, target(ram));
    act(&mut g, Action::FinishTargets);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    for id in [equipment, anthem, ram] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
}

#[test]
fn solidarity_doubles_counters_after_heroic_and_panoply_including_opposing_creatures() {
    verify_cost(
        "Nature's Panoply",
        "Bear Cub",
        [0, 0, 0, 0, 1, 0],
        [0, 0, 0, 0, 1, 2],
        false,
    );
    verify_cost(
        "Solidarity of Heroes",
        "Bear Cub",
        [0, 0, 0, 0, 1, 1],
        [0, 0, 0, 0, 1, 1],
        false,
    );
    let mut g = scenario(P);
    let hero = put(&mut g, P, "Pheres-Band Thunderhoof", Zone::Battlefield);
    let foe = put(&mut g, Q, "Pheres-Band Thunderhoof", Zone::Battlefield);
    let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    group(&mut g, "Nature's Panoply", &[hero, foe]);
    settle(&mut g);
    assert_eq!(stats(&g, hero), (6, 7));
    assert_eq!(stats(&g, foe), (4, 5));
    group(&mut g, "Solidarity of Heroes", &[foe, bear, hero]);
    settle(&mut g);
    for (id, n) in [(hero, 10), (foe, 2), (bear, 0)] {
        assert_eq!(g.counter_count(id, CounterKind::PlusOne), n);
    }
    cleanup(&mut g);
    assert_eq!(stats(&g, hero), (13, 14));
}

#[test]
fn hubris_and_silence_include_bestowed_and_opposing_auras_but_leave_equipment() {
    verify_cost(
        "Silence the Believers",
        "Bear Cub",
        [0, 0, 2, 0, 0, 2],
        [0, 0, 1, 0, 0, 2],
        false,
    );
    let mut g = scenario(P);
    let host = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let other = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let bow = put(&mut g, Q, "Armory of Iroas", Zone::Battlefield);
    assert!(g.attach_equipment(g.object_ref(bow), g.object_ref(host)));
    let aura = put(&mut g, Q, "Pacifism", Zone::Battlefield);
    g.state.objects[aura as usize].attached_to = Some(g.object_ref(host));
    let bestowed = put(&mut g, P, "Gnarled Scarhide", Zone::Hand);
    let action = Action::AnnouncePrintedManaAlternative {
        object: g.object_ref(bestowed),
        face: CastFace::Bestow,
        cost: ManaCost::with_symbols(3, &[ChoiceColor::Black]),
        flash_surcharge: false,
        origin: PaidCastOrigin::Ordinary,
    };
    act(&mut g, action);
    act(&mut g, target(host));
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    pay(&mut g);
    settle(&mut g);
    assert!(g.has_subtype(bestowed, "Aura"));
    for (name, dest) in [
        ("Hubris", Zone::Hand),
        ("Silence the Believers", Zone::Exile),
    ] {
        let mut branch = g.clone();
        let ids = if dest == Zone::Hand {
            &[host][..]
        } else {
            &[host, other][..]
        };
        group(&mut branch, name, ids);
        settle(&mut branch);
        for &id in &[host, aura, bestowed] {
            assert_eq!(branch.object_view(id).zone, dest);
        }
        assert_eq!(
            branch.object_view(other).zone,
            if dest == Zone::Hand {
                Zone::Battlefield
            } else {
                Zone::Exile
            }
        );
        assert!(branch.on_battlefield(bow));
        assert!(branch.state.objects[bow as usize].attached_to.is_none());
    }
}

#[test]
fn harness_untaps_both_sides_and_returns_only_the_borrowed_creature() {
    verify_cost(
        "Harness by Force",
        "Bear Cub",
        [0, 0, 0, 2, 0, 1],
        [0, 0, 0, 1, 0, 2],
        false,
    );
    let mut g = scenario(P);
    let own = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let foreign = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    for id in [own, foreign] {
        g.state.objects[id as usize].tapped = true;
    }
    group(&mut g, "Harness by Force", &[own, foreign]);
    settle(&mut g);
    for id in [own, foreign] {
        assert_eq!(g.object_view(id).controller, P);
        assert!(!g.object_view(id).tapped);
        assert!(g.keywords(id).contains(Keywords::HASTE));
    }
    cleanup(&mut g);
    for (id, player) in [(own, P), (foreign, Q)] {
        assert_eq!(g.object_view(id).controller, player);
        assert!(!g.keywords(id).contains(Keywords::HASTE));
    }
}
