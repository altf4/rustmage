use crate::support::*;
use rustmage_core::{cards::*, engine::*};

#[test]
fn boons_size_uses_the_greatest_remaining_permanent_at_resolution() {
    let p = Player::P0;
    let mut g = scenario(p);
    let high = put(&mut g, p, "Greater Tanuki", Zone::Battlefield);
    let mid = put(&mut g, p, "Bamboo Grove Archer", Zone::Battlefield);
    let recipient = put(&mut g, p.other(), "Fang of Shigeki", Zone::Battlefield);
    g.state.objects[recipient as usize].tapped = true;
    let spell = put(&mut g, p, "Boon of Boseiju", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(recipient)));
    g.move_object(high, Zone::Hand);
    settle(&mut g);
    assert_eq!(g.stats(recipient).power, 3);
    assert!(!g.object_view(recipient).tapped);
    assert!(
        g.keywords(mid)
            .contains(Keywords::REACH.union(Keywords::DEFENDER))
    );
    assert!(g.keywords(recipient).contains(Keywords::DEATHTOUCH));
}

#[test]
fn safekeeping_rescues_an_enchantment_creature_from_fade() {
    let p = Player::P1;
    let mut g = scenario(p);
    let target = put(&mut g, p.other(), "Fang of Shigeki", Zone::Battlefield);
    let fade = put(&mut g, p, "Fade into Antiquity", Zone::Hand);
    let save = put(&mut g, p.other(), "Tamiyo's Safekeeping", Zone::Hand);
    cast(&mut g, fade, Some(Target::Card(target)));
    act(&mut g, Action::Pass);
    cast(&mut g, save, Some(Target::Card(target)));
    settle(&mut g);
    assert!(
        g.keywords(target)
            .contains(Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE))
    );
    assert_eq!(g.object_view(target).zone, Zone::Battlefield);
    assert_eq!(g.state.players[p.other().index()].life, 22);
}

#[test]
fn the_masters_anthem_applies_once_to_each_other_ninja_or_rogue() {
    let p = Player::P0;
    let mut g = scenario(p);
    let master = put(&mut g, p, "Silver-Fur Master", Zone::Battlefield);
    let ninja = put(&mut g, p, "Kappa Tech-Wrecker", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Kappa Tech-Wrecker", Zone::Battlefield);
    assert_eq!(
        g.stats(master),
        Stats {
            power: 2,
            toughness: 2
        }
    );
    assert_eq!(
        g.stats(ninja),
        Stats {
            power: 2,
            toughness: 4
        }
    );
    assert_eq!(
        g.stats(enemy),
        Stats {
            power: 1,
            toughness: 3
        }
    );
    g.move_object(master, Zone::Hand);
    assert_eq!(
        g.stats(ninja),
        Stats {
            power: 1,
            toughness: 3
        }
    );
}

#[test]
fn kodama_and_hot_spring_track_the_same_modified_creatures() {
    let p = Player::P1;
    let mut g = scenario(p);
    let ally = put(&mut g, p, "Fang of Shigeki", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Fang of Shigeki", Zone::Battlefield);
    let kodama = put(&mut g, p, "Kodama of the West Tree", Zone::Battlefield);
    put(&mut g, p, "Invigorating Hot Spring", Zone::Battlefield);
    let gifts = Keywords::TRAMPLE.union(Keywords::HASTE);
    assert!(!g.keywords(ally).contains(gifts));
    g.add_counter(ally, CounterKind::Shield, 1);
    g.add_counter(enemy, CounterKind::Shield, 1);
    assert!(g.keywords(ally).contains(gifts));
    assert!(!g.keywords(enemy).contains(gifts));
    g.move_object(kodama, Zone::Graveyard);
    assert!(g.keywords(ally).contains(Keywords::HASTE));
    assert!(!g.keywords(ally).contains(Keywords::TRAMPLE));
}
