//! Type, attachment and controller changes during Aura resolution.
use crate::{
    activation, flows::start_step, forks::branch, passes, pay_if_pending, support::*, target_card,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand};
use rustmage_core::{cards::*, engine::*};

#[test]
fn hex_requires_a_bearer_at_both_checks_and_destroys_the_current_one_without_targeting() {
    let mut g = scenario(P);
    let gear = put(&mut g, Q, "Bonesplitter", Battlefield);
    let body = put(&mut g, Q, "Bear Cub", Battlefield);
    let other = put(&mut g, Q, "Gladecover Scout", Battlefield);
    let unrelated = put(&mut g, P, "Ornithopter", Battlefield);
    let aura = put(&mut g, P, "Artificer's Hex", Hand);
    act(&mut g, Action::AnnounceCast { card: aura });
    reject(&mut g, target_card(unrelated));
    branch(&mut g, target_card(gear));
    pay(&mut g);
    settle(&mut g);
    let mut bare = g.clone();
    start_step(&mut bare, Step::Upkeep);
    assert!(bare.state.stack.is_empty());

    assert!(g.attach_equipment(g.object_ref(gear), g.object_ref(body)));
    let mut theirs = g.clone();
    theirs.state.active = Q;
    start_step(&mut theirs, Step::Upkeep);
    assert!(theirs.state.stack.is_empty());

    start_step(&mut g, Step::Upkeep);
    assert_eq!(g.state.stack.len(), 1);
    assert!(g.state.stack[0].targets.is_empty());
    let mut detached = g.clone();
    assert!(detached.unattach(detached.object_ref(gear)));
    settle(&mut detached);
    assert!(detached.on_battlefield(body));

    assert!(g.attach_equipment(g.object_ref(gear), g.object_ref(other)));
    assert!(g.keywords(other).contains(Keywords::HEXPROOF));
    g.move_object(aura, Graveyard);
    // If the Equipment also leaves, the trigger still refers to it.
    // Pay No Heed can choose it even though the intervening condition will fail.
    let mut gone = g.clone();
    let source = gone.object_ref(gear);
    gone.move_object(gear, Graveyard);
    let shield = put(&mut gone, P, "Pay No Heed", Hand);
    cast(&mut gone, shield, None);
    passes(&mut gone);
    branch(&mut gone, Action::ChooseDamageSource { source });
    settle(&mut gone);
    assert!(gone.on_battlefield(other));
    assert_eq!(
        gone.observe(Q).chosen_source_shields.unwrap()[0].chosen,
        DamageSourceRef::Object(source)
    );

    settle(&mut g);
    assert!(g.on_battlefield(body));
    assert_eq!(g.object_view(other).zone, Graveyard);
    assert_eq!(g.object_view(gear).attached_to, None);
}

#[test]
fn awaken_animates_an_opposing_mountain_and_preserves_both_land_types_and_mana_abilities() {
    let mut g = scenario(P);
    let land = put(&mut g, Q, "Blood Crypt", Battlefield);
    let swamp = put(&mut g, P, "Swamp", Battlefield);
    let warrior = put(&mut g, P, "Tidal Warrior", Battlefield);
    let aura = put(&mut g, P, "Awaken the Ancient", Hand);
    g.state.objects[land as usize].summoning_sick = true;
    act(&mut g, Action::AnnounceCast { card: aura });
    reject(&mut g, target_card(swamp));
    branch(&mut g, target_card(land));
    pay(&mut g);
    passes(&mut g);
    assert!(g.state.stack.is_empty());
    let view = g.object_view(land);
    assert_eq!(view.controller, Q);
    assert_eq!(view.kinds, LAND_KIND | CREATURE_KIND);
    assert_eq!(view.colors, colors::RED);
    assert_eq!(stats(&g, land), (7, 7));
    for subtype in ["Swamp", "Mountain", "Giant"] {
        assert!(g.has_subtype(land, subtype));
    }
    assert!(g.keywords(land).contains(Keywords::HASTE));
    let mut printed = g.clone();
    act(&mut printed, Action::Pass);
    printed.state.players[1].mana = [0; 6];
    let mut other = printed.clone();
    branch(&mut printed, Action::TapMana { card: land });
    assert_eq!(printed.state.players[1].mana, [0, 0, 1, 0, 0, 0]);
    let grantor = other.object_ref(land);
    branch(
        &mut other,
        Action::TapGrantedMana {
            card: land,
            grantor,
            production: [0, 0, 0, 1, 0, 0],
        },
    );
    assert_eq!(other.state.players[1].mana, [0, 0, 0, 1, 0, 0]);

    act(&mut g, activation(warrior, 0));
    act(&mut g, target_card(land));
    pay_if_pending(&mut g);
    settle(&mut g);
    assert!(g.has_subtype(land, "Island"));
    assert_eq!(g.object_view(aura).zone, Graveyard);
    assert!(!g.is_creature(land));
    assert!(!g.keywords(land).contains(Keywords::HASTE));
}

#[test]
fn embrace_belongs_to_the_aura_controller_and_pumps_the_current_or_last_exact_bearer() {
    let mut g = scenario(P);
    let bear = put(&mut g, Q, "Bear Cub", Battlefield);
    let other = put(&mut g, P, "Hill Giant", Battlefield);
    let aura = put(&mut g, P, "Shiv's Embrace", Hand);
    cast(&mut g, aura, Some(Target::Card(bear)));
    settle(&mut g);
    assert_eq!(stats(&g, bear), (4, 4));
    assert!(g.keywords(bear).contains(Keywords::FLYING));
    let mut theirs = g.clone();
    act(&mut theirs, Action::Pass);
    reject(&mut theirs, activation(aura, 0));
    g.state.players[0].mana = [0, 0, 0, 2, 0, 0];
    for _ in 0..2 {
        act(&mut g, activation(aura, 0));
        pay(&mut g);
    }
    assert_eq!(g.state.players[0].mana, [0; 6]);
    let mut moved = g.clone();
    moved.reattach_battlefield_aura(moved.object_ref(aura), moved.object_ref(other));
    settle(&mut moved);
    assert_eq!(stats(&moved, other), (7, 5));
    assert_eq!(stats(&moved, bear), (2, 2));
    moved.finish_cleanup();
    assert_eq!(stats(&moved, other), (5, 5));

    g.move_object(aura, Graveyard);
    let mut blink = g.clone();
    blink.move_object(bear, Exile);
    blink.move_object(bear, Battlefield);
    settle(&mut blink);
    assert_eq!(stats(&blink, bear), (2, 2));
    settle(&mut g);
    assert!(!g.keywords(bear).contains(Keywords::FLYING));
    assert_eq!(stats(&g, bear), (4, 2));
    g.finish_cleanup();
    assert_eq!(stats(&g, bear), (2, 2));
}
