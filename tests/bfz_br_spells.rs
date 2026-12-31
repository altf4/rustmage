//! Distinct target, mana receipt, and named search behavior on BFZ spells.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn crumble_to_dust_searches_the_lands_controller_and_never_refunds_a_hand_card() {
    let p = Player::P0;
    let q = p.other();
    let mut root = scenario(p);
    let name = "Adarkar Wastes";
    let battlefield = put(&mut root, p, name, Zone::Battlefield);
    root.change_controller(root.object_ref(battlefield), q);
    let hand = put(&mut root, q, name, Zone::Hand);
    let grave = put(&mut root, q, name, Zone::Graveyard);
    let library = put(&mut root, q, name, Zone::Library);
    let caster_copy = put(&mut root, p, name, Zone::Hand);
    let basic = put(&mut root, q, "Island", Zone::Battlefield);
    let other_name = put(&mut root, q, "Fabled Passage", Zone::Hand);
    let spell = put(&mut root, p, "Crumble to Dust", Zone::Hand);
    act(&mut root, Action::AnnounceCast { card: spell });
    reject(
        &mut root,
        Action::ChooseTarget {
            target: Target::Card(basic),
        },
    );
    act(
        &mut root,
        Action::ChooseTarget {
            target: Target::Card(battlefield),
        },
    );
    pay(&mut root);
    passes(&mut root);
    assert_eq!(root.object_view(battlefield).zone, Zone::Exile);
    assert_eq!(root.actor(), Some(p));
    assert!(root.observe(q).effect_choice.is_none());

    let mut fail_to_find = root.clone();
    let seed = fail_to_find.state.rng;
    act(&mut fail_to_find, Action::FinishSearch);
    settle(&mut fail_to_find);
    assert_ne!(fail_to_find.state.rng, seed);
    assert_eq!(fail_to_find.object_view(hand).zone, Zone::Hand);
    assert_eq!(fail_to_find.object_view(library).zone, Zone::Library);

    for card in [caster_copy, other_name] {
        let object = root.object_ref(card);
        reject(&mut root, Action::SelectResolutionExile { object });
    }
    for card in [hand, grave, library] {
        let object = root.object_ref(card);
        act(&mut root, Action::SelectResolutionExile { object });
    }
    act(&mut root, Action::FinishSearch);
    settle(&mut root);
    for card in [battlefield, hand, grave, library] {
        assert_eq!(root.object_view(card).zone, Zone::Exile);
    }
    assert_eq!(root.object_view(caster_copy).zone, Zone::Hand);
    assert_eq!(root.object_view(other_name).zone, Zone::Hand);
    assert_eq!(root.state.players[q.index()].cards_drawn_this_turn, 0);
}

#[test]
fn converge_counts_distinct_paid_colors_for_radiant_flames_and_painful_truths() {
    let p = Player::P1;
    let q = p.other();
    for (flames, name) in [(true, "Radiant Flames"), (false, "Painful Truths")] {
        let mut root = scenario(p);
        let spell = put(&mut root, p, name, Zone::Hand);
        let own = put(&mut root, p, "Hill Giant", Zone::Battlefield);
        let opponent = put(&mut root, q, "Hill Giant", Zone::Battlefield);
        let land = put(&mut root, p, "Mountain", Zone::Battlefield);
        let required_slot = if flames { 3 } else { 2 };
        for (copy, repeat, expected) in [(false, false, 2), (false, true, 1), (true, false, 0)] {
            let mut game = root.clone();
            let mut payment = [0; 6];
            payment[required_slot] = 1;
            payment[if repeat { required_slot } else { 1 }] += 1;
            payment[5] = 1;
            act(&mut game, Action::AnnounceCast { card: spell });
            act(&mut game, Action::PayCosts { payment });
            if copy {
                let reverse = put(&mut game, p, "Narset's Reversal", Zone::Hand);
                cast(&mut game, reverse, Some(Target::Spell(spell)));
                passes(&mut game);
                if game.legal_actions().contains(&Action::FinishStackTargets) {
                    act(&mut game, Action::FinishStackTargets);
                }
            }
            settle(&mut game);
            assert_eq!(
                game.object_view(spell).zone,
                if copy { Zone::Hand } else { Zone::Graveyard },
                "{name}"
            );
            if flames {
                assert_eq!(game.object_view(own).damage, expected);
                assert_eq!(game.object_view(opponent).damage, expected);
                assert_eq!(game.object_view(land).damage, 0);
            } else {
                assert_eq!(game.state.players[p.index()].life, 20 - expected);
                assert_eq!(
                    game.state.players[p.index()].cards_drawn_this_turn,
                    expected as u64
                );
            }
        }
    }
}

#[test]
fn grip_of_desolation_can_target_one_creature_land_twice_or_resolve_on_one_remaining_target() {
    let p = Player::P1;
    let q = p.other();
    let mut root = scenario(p);
    let land = put(&mut root, p, "Swamp", Zone::Battlefield);
    let other_land = put(&mut root, q, "Forest", Zone::Battlefield);
    let other_creature = put(&mut root, q, "Grizzly Bears", Zone::Battlefield);
    let animate = put(&mut root, p, "Elemental Uprising", Zone::Hand);
    let spell = put(&mut root, p, "Grip of Desolation", Zone::Hand);
    cast(&mut root, animate, Some(Target::Card(land)));
    settle(&mut root);
    assert_eq!(stats(&root, land), (4, 4));

    let mut overlapped = root.clone();
    announce(
        &mut overlapped,
        spell,
        &[Target::Card(land), Target::Card(land)],
    );
    settle(&mut overlapped);
    assert_eq!(overlapped.object_view(land).zone, Zone::Exile);

    announce(
        &mut root,
        spell,
        &[Target::Card(other_creature), Target::Card(other_land)],
    );
    let bounce = put(&mut root, p, "Unsummon", Zone::Hand);
    cast(&mut root, bounce, Some(Target::Card(other_creature)));
    settle(&mut root);
    assert_eq!(root.object_view(other_creature).zone, Zone::Hand);
    assert_eq!(root.object_view(other_land).zone, Zone::Exile);
    assert!(root.on_battlefield(land));
}

#[test]
fn touch_of_the_void_exiles_a_creature_it_damaged_this_turn_and_can_hit_a_player() {
    let p = Player::P1;
    let q = p.other();
    let mut root = scenario(p);
    let touch = put(&mut root, p, "Touch of the Void", Zone::Hand);
    let creature = put(&mut root, q, "Colossal Dreadmaw", Zone::Battlefield);
    let destroy = put(&mut root, p, "Murder", Zone::Hand);
    let mut player = root.clone();
    cast(&mut player, touch, Some(Target::Player(q)));
    settle(&mut player);
    assert_eq!(player.state.players[q.index()].life, 17);
    for prevented in [false, true] {
        let mut game = root.clone();
        if prevented {
            game.add_counter(creature, CounterKind::Shield, 1);
        }
        cast(&mut game, touch, Some(Target::Card(creature)));
        settle(&mut game);
        assert_eq!(
            game.object_view(creature).damage,
            if prevented { 0 } else { 3 }
        );
        cast(&mut game, destroy, Some(Target::Card(creature)));
        settle(&mut game);
        assert_eq!(
            game.object_view(creature).zone,
            if prevented {
                Zone::Graveyard
            } else {
                Zone::Exile
            }
        );
    }
}
