//! Devoid changes colors independently of colored casting costs and color identity.
use crate::ogw_wu_support::*;

const C: Mana = [0, 0, 0, 0, 0, 1];

fn mana(card: CardId) -> Action {
    Action::ActivateMana {
        card,
        ability: 0,
        production: C,
        payment: [0; 6],
        counter_payment: Counters::default(),
    }
}

#[test]
fn devoid_spells_are_colorless_with_their_own_colored_printed_prices() {
    for (name, generic, blue) in [
        ("Abstruse Interference", 2, 1),
        ("Blinding Drone", 1, 1),
        ("Cultivator Drone", 2, 1),
        ("Deepfathom Skulker", 5, 1),
        ("Dimensional Infiltrator", 1, 1),
        ("Eldrazi Displacer", 2, 0),
        ("Gravity Negator", 3, 1),
        ("Prophet of Distortion", 0, 1),
        ("Slip Through Space", 0, 1),
        ("Thought Harvester", 3, 1),
        ("Void Shatter", 1, 2),
    ] {
        let card = Card::from_name(name).unwrap();
        assert!(card.has_devoid(), "{name}");
        assert_eq!(card.colors(), 0, "{name}");
        assert_eq!(
            card.color_identity(),
            if blue > 0 {
                colors::BLUE
            } else {
                colors::WHITE
            },
            "{name}"
        );
        assert_eq!(
            card.cost(),
            ([u32::from(blue == 0), blue, 0, 0, 0, 0], generic),
            "{name}"
        );
    }
}

#[test]
fn interference_makes_a_sacrificable_scion_whether_or_not_the_spell_controller_pays() {
    let mut root = scenario(P);
    let spell = cast_from_hand(&mut root, "Hill Giant", None);
    act(&mut root, Action::Pass);
    cast_from_hand(
        &mut root,
        "Abstruse Interference",
        Some(Target::Spell(spell)),
    );
    let mut gone = root.clone();
    let item = gone.state.stack[0].id;
    assert!(gone.counter_stack_item(item, false));
    settle(&mut gone);
    assert_eq!(gone.controlled_token_ids(Q).count(), 0);
    passes(&mut root);
    assert_eq!(root.actor(), Some(P));
    for paid in [true, false] {
        let mut g = root.clone();
        let action = if paid {
            Action::PayResolutionMana { payment: C }
        } else {
            Action::DeclineResolutionMana
        };
        branch(&mut g, action);
        settle(&mut g);
        assert_eq!(
            g.object_view(spell).zone,
            if paid {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
        assert_eq!(g.controlled_token_ids(Q).count(), 1);
        let id = g.controlled_token_ids(Q).next().unwrap();
        let token = g.object_view(id);
        assert_eq!((token.power, token.toughness, token.colors), (1, 1, 0));
        assert!(token.has_subtype("Eldrazi") && token.has_subtype("Scion"));
        g.state.players[1].mana = [0; 6];
        if g.actor() != Some(Q) {
            act(&mut g, Action::Pass);
        }
        act(&mut g, mana(id));
        assert_eq!(g.state.players[1].mana, C);
        assert!(!g.on_battlefield(id));
    }
}

#[test]
fn void_shatter_exiles_a_countered_spell_but_leaves_an_uncounterable_spell_alone() {
    for (name, zone) in [
        ("Bear Cub", Zone::Exile),
        ("Sphinx of the Final Word", Zone::Battlefield),
    ] {
        let mut g = scenario(P);
        let spell = cast_from_hand(&mut g, name, None);
        act(&mut g, Action::Pass);
        let response = cast_from_hand(&mut g, "Void Shatter", Some(Target::Spell(spell)));
        settle(&mut g);
        assert_eq!(g.object_view(spell).zone, zone);
        assert_eq!(g.object_view(response).zone, Zone::Graveyard);
    }
}

#[test]
fn cultivator_funds_a_devoid_spell_or_a_colorless_activation_and_keeps_the_restriction_when_gone() {
    let mut g = scenario(P);
    let drone = cast_from_hand(&mut g, "Cultivator Drone", None);
    settle(&mut g);
    assert_eq!(stats(&g, drone), (2, 3));
    assert_eq!(g.object_view(drone).colors, 0);
    reject(&mut g, mana(drone));
    g.state.objects[drone as usize].summoning_sick = false;
    g.state.players[0].mana = [0, 1, 0, 0, 0, 0];
    let spell = named(&mut g, P, "Blinding Drone", Zone::Hand);
    let colored = put(&mut g, P, "Refocus", Zone::Hand);
    reject(&mut g, Action::AnnounceCast { card: colored });
    let mut castable = g.clone();
    act(&mut castable, Action::AnnounceCast { card: spell });
    act(&mut castable, mana(drone));
    pay(&mut castable);
    assert_eq!(castable.object_view(spell).colors, 0);
    settle(&mut castable);
    assert_eq!(castable.state.players[0].mana, [0; 6]);
    assert_eq!(stats(&castable, spell), (1, 3));

    let equipment = put(&mut g, P, "Short Bow", Zone::Battlefield);
    let host = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    branch(&mut g, mana(drone));
    g.move_object(drone, Zone::Exile);
    assert_eq!(
        g.observe(P).mana_lots[0].restriction,
        ManaRestrictionView::ColorlessSpellOrPermanentActivationOrColorlessCost
    );
    reject(&mut g, Action::AnnounceCast { card: colored });
    let mut color_changed = g.clone();
    color_changed.set_color_effects(&[equipment], colors::RED, AnimationDuration::EndOfTurn);
    color_changed.state.players[0].mana[1] = 0;
    reject(&mut color_changed, activate(equipment));
    act(&mut g, activate(equipment));
    act(&mut g, target(host));
    act(&mut g, Action::PayCosts { payment: C });
    settle(&mut g);
    assert_eq!(
        g.object_view(equipment).attached_to,
        Some(g.object_ref(host))
    );
    assert_eq!(g.state.players[0].mana, [0, 1, 0, 0, 0, 0]);
}

#[test]
fn blinding_drone_requires_true_colorless_mana_and_a_ready_tap_source() {
    let mut g = scenario(P);
    let drone = cast_from_hand(&mut g, "Blinding Drone", None);
    settle(&mut g);
    let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    reject(&mut g, activate(drone));
    g.state.objects[drone as usize].summoning_sick = false;
    g.state.players[0].mana = [0, 3, 0, 0, 0, 0];
    reject(&mut g, activate(drone));
    g.state.players[0].mana = C;
    act(&mut g, activate(drone));
    act(&mut g, target(enemy));
    pay(&mut g);
    assert!(g.object_view(drone).tapped && !g.object_view(enemy).tapped);
    settle(&mut g);
    assert!(g.object_view(enemy).tapped);
    assert_eq!(g.state.players[0].mana, [0; 6]);
}

#[test]
fn prophet_draws_repeatedly_even_while_tapped_and_summoning_sick() {
    let mut g = scenario(P);
    let source = cast_from_hand(&mut g, "Prophet of Distortion", None);
    settle(&mut g);
    g.state.objects[source as usize].tapped = true;
    g.state.players[0].mana = [0, 8, 0, 0, 0, 0];
    reject(&mut g, activate(source));
    for n in 1..=2 {
        g.state.players[0].mana = [0, 3, 0, 0, 0, 1];
        act(&mut g, activate(source));
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.hand_count(P), n);
        assert_eq!(g.state.players[0].mana, [0; 6]);
    }
}

#[test]
fn displacer_blinks_another_creature_tapped_under_its_owner_and_does_not_return_tokens() {
    let mut g = scenario(Q);
    let source = named(&mut g, P, "Eldrazi Displacer", Zone::Battlefield);
    let stolen = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let old = g.object_ref(stolen);
    g.record_control(old, P, None);
    g.add_counter(stolen, CounterKind::PlusOne, 2);
    g.create_tokens(Q, Card::from_catalogue_id(5258), 1, false);
    let token = g.controlled_token_ids(Q).next().unwrap();
    act(&mut g, Action::Pass);
    g.state.players[0].mana = [2, 0, 0, 0, 0, 1];
    act(&mut g, activate(source));
    reject(&mut g, target(source));
    let mut copy = g.clone();
    act(&mut copy, target(token));
    pay(&mut copy);
    settle(&mut copy);
    assert_eq!(copy.controlled_token_ids(Q).count(), 0);
    act(&mut g, target(stolen));
    pay(&mut g);
    settle(&mut g);
    assert_ne!(g.object_ref(stolen), old);
    let returned = g.object_view(stolen);
    assert!(returned.tapped);
    assert_eq!((returned.controller, returned.zone), (Q, Zone::Battlefield));
    assert_eq!(stats(&g, stolen), (2, 2));
    assert_eq!(g.state.players[0].mana, [0; 6]);
}

#[test]
fn infiltrator_exiles_the_opponents_top_card_and_can_bounce_only_that_source_for_a_land() {
    for (name, land) in [("Forest", true), ("Bear Cub", false)] {
        let mut g = scenario(Q);
        let top = put(&mut g, Q, name, Zone::Library);
        act(&mut g, Action::Pass);
        let source = cast_from_hand(&mut g, "Dimensional Infiltrator", None);
        settle(&mut g);
        assert!(
            g.keywords(source)
                .contains(Keywords::FLASH.union(Keywords::FLYING))
        );
        act(&mut g, Action::Pass);
        g.state.players[0].mana = [0, 1, 0, 0, 0, 1];
        act(&mut g, activate(source));
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Player(P),
            },
        );
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Player(Q),
            },
        );
        pay(&mut g);
        let mut stale = g.clone();
        stale.move_object(source, Zone::Exile);
        stale.move_object(source, Zone::Battlefield);
        settle(&mut stale);
        assert!(stale.on_battlefield(source));
        assert_eq!(stale.object_view(top).zone, Zone::Exile);
        passes(&mut g);
        assert_eq!(g.object_view(top).zone, Zone::Exile);
        assert!(
            g.observe(P)
                .objects
                .iter()
                .any(|o| o.id == top && o.zone == Zone::Exile)
        );
        if land {
            let mut decline = g.clone();
            act(&mut decline, Action::ChooseOptional { accept: false });
            assert!(decline.on_battlefield(source));
            branch(&mut g, Action::ChooseOptional { accept: true });
        }
        settle(&mut g);
        assert_eq!(
            g.object_view(source).zone,
            if land { Zone::Hand } else { Zone::Battlefield }
        );
    }
}

#[test]
fn negator_targets_another_creature_then_can_use_cultivator_mana_to_grant_flying() {
    let mut g = scenario(P);
    let source = named(&mut g, P, "Gravity Negator", Zone::Battlefield);
    let drone = named(&mut g, P, "Cultivator Drone", Zone::Battlefield);
    let foe = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    assert!(g.keywords(source).contains(Keywords::FLYING));
    g.state.players[0].mana = [0; 6];
    attack(&mut g, &[source]);
    reject(&mut g, target(source));
    act(&mut g, target(foe));
    finish_targets(&mut g);
    let mut lost = g.clone();
    lost.move_object(foe, Zone::Hand);
    settle(&mut lost);
    assert!(!lost.object_view(drone).tapped);
    passes(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    assert!(!decline.keywords(foe).contains(Keywords::FLYING));
    act(&mut g, mana(drone));
    branch(&mut g, Action::PayResolutionMana { payment: C });
    settle(&mut g);
    assert!(g.keywords(foe).contains(Keywords::FLYING));
    g.finish_cleanup();
    assert!(!g.keywords(foe).contains(Keywords::FLYING));
}

#[test]
fn skulker_evades_a_blocker_and_offers_one_draw_per_successful_combat_dealer() {
    let mut g = scenario(P);
    let source = named(&mut g, P, "Deepfathom Skulker", Zone::Battlefield);
    let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    g.state.players[0].mana = [0, 3, 0, 0, 0, 1];
    act(&mut g, activate(source));
    act(&mut g, target(ally));
    pay(&mut g);
    settle(&mut g);
    assert!(!g.can_block_pair(enemy, ally));
    assert!(g.can_block_pair(enemy, source));
    let events = [
        (source, Q, true),
        (ally, Q, true),
        (ally, Q, false),
        (enemy, P, true),
    ]
    .map(|(dealer, player, combat)| DamageEvent {
        source: g.damage_source(dealer),
        target: Target::Player(player),
        amount: 1,
        preventable: true,
        combat,
    });
    g.apply_damage_batch(&events);
    g.prepare_triggers();
    order_triggers(&mut g);
    assert_eq!(g.state.stack.len(), 2);
    for accept in [false, true] {
        passes(&mut g);
        assert_eq!(g.actor(), Some(P));
        act(&mut g, Action::ChooseOptional { accept });
        assert_eq!(g.hand_count(P), usize::from(accept));
    }
    settle(&mut g);
    g.finish_cleanup();
    assert!(!g.keywords(ally).contains(Keywords::CANT_BE_BLOCKED));
}

#[test]
fn slip_draws_and_prevents_blocks_only_if_its_target_remains_legal() {
    let mut g = scenario(P);
    let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    cast_from_hand(&mut g, "Slip Through Space", Some(Target::Card(ally)));
    let mut lost = g.clone();
    lost.move_object(ally, Zone::Exile);
    settle(&mut lost);
    assert_eq!(lost.hand_count(P), 0);
    settle(&mut g);
    assert!(!g.can_block_pair(foe, ally));
    assert_eq!(g.hand_count(P), 1);
    g.finish_cleanup();
    assert!(!g.keywords(ally).contains(Keywords::CANT_BE_BLOCKED));
}

#[test]
fn harvester_exiles_for_friendly_artifact_and_devoid_casts_only() {
    let mut g = scenario(P);
    let source = cast_from_hand(&mut g, "Thought Harvester", None);
    settle(&mut g);
    assert!(g.keywords(source).contains(Keywords::FLYING));
    assert_eq!(g.state.players[1].library.len(), 8);
    cast_from_hand(&mut g, "Bear Cub", None);
    settle(&mut g);
    assert_eq!(g.state.players[1].library.len(), 8);
    for name in ["Ornithopter", "Prophet of Distortion"] {
        let top = g.top_library_card(Q).unwrap();
        let spell = cast_from_hand(&mut g, name, None);
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Player(P),
            },
        );
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Player(Q),
            },
        );
        finish_targets(&mut g);
        passes(&mut g);
        assert_eq!(g.object_view(top).zone, Zone::Exile);
        assert_eq!(g.object_view(spell).zone, Zone::Stack);
        settle(&mut g);
    }
    assert_eq!(g.state.players[1].library.len(), 6);
}
