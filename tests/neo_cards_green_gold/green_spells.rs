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
