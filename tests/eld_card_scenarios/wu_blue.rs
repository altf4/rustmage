//! Public and private choices, target-dependent costs and live rules in blue.
use crate::common::*;
use crate::iko_mana::assert_colors;

fn upkeep(g: &mut Game, seat: Player) {
    g.state.active = seat;
    g.state.priority = seat;
    g.begin_step(Step::Upkeep);
    g.prepare_triggers();
}

fn scry(g: &mut Game, count: usize) {
    let remaining = g.observe(P0).library_choice.unwrap().remaining;
    assert_eq!(remaining.len(), count);
    assert!(g.observe(P1).library_choice.is_none());
    for (index, card) in remaining.into_iter().enumerate() {
        let destination = if index == 0 {
            LibraryDestination::Bottom
        } else {
            LibraryDestination::Top
        };
        branch(
            g,
            Action::ArrangeLibrary {
                card: card.id,
                destination,
            },
        );
    }
    settle(g);
}

#[test]
fn corridor_monitor_untaps_only_a_controlled_creature_or_artifact() {
    let mut g = scenario(P0);
    let card = put(&mut g, P0, "Corridor Monitor", Zone::Hand);
    let enemy = put(&mut g, P1, "Bear Cub", Zone::Battlefield);
    let own = put(&mut g, P0, "Bear Cub", Zone::Battlefield);
    let artifact = put(&mut g, P0, "Short Bow", Zone::Battlefield);
    let land = put(&mut g, P0, "Forest", Zone::Battlefield);
    for id in [own, artifact, enemy, land] {
        g.state.objects[id as usize].tapped = true;
    }
    cast(&mut g, card, None);
    pass_pair(&mut g);
    reject(&mut g, target(enemy));
    reject(&mut g, target(land));
    assert!(g.legal_actions().contains(&target(card)));
    for id in [own, artifact] {
        let mut child = g.clone();
        aim(&mut child, Target::Card(id));
        settle(&mut child);
        assert_eq!(stats(&child, card), (1, 4));
        assert!(!child.object_view(id).tapped);
    }
}

#[test]
fn didnt_say_please_mills_the_spell_controller_even_if_the_spell_cannot_be_countered() {
    for counter_name in ["Didn't Say Please", "Thought Collapse"] {
        for (name, expected) in [
            ("Bear Cub", Zone::Graveyard),
            ("Hullbreaker Horror", Zone::Battlefield),
        ] {
            let mut g = scenario(P1);
            let spell = put(&mut g, P1, name, Zone::Hand);
            let counter = put(&mut g, P0, counter_name, Zone::Hand);
            cast(&mut g, spell, None);
            act(&mut g, Action::Pass);
            cast(&mut g, counter, Some(Target::Spell(spell)));
            settle(&mut g);
            assert_eq!(g.object_view(spell).zone, expected);
            assert_eq!(
                [P0, P1].map(|p| g.state.players[p.index()].library.len()),
                [8, 5]
            );
        }
    }
}

#[test]
fn emry_discounts_before_entry_then_mills_and_allows_one_exact_paid_artifact_cast() {
    let mut g = scenario(P0);
    let emry = put(&mut g, P0, "Emry, Lurker of the Loch", Zone::Hand);
    put(&mut g, P0, "Gingerbrute", Zone::Battlefield);
    put(&mut g, P0, "Short Bow", Zone::Battlefield);
    let artifact = put(&mut g, P0, "Short Bow", Zone::Library);
    let other = put(&mut g, P0, "Short Bow", Zone::Graveyard);
    let rival = put(&mut g, P1, "Short Bow", Zone::Graveyard);
    let wrong = put(&mut g, P0, "Bear Cub", Zone::Graveyard);
    cast_exact(&mut g, emry, None, [0, 1, 0, 0, 0, 0]);
    settle(&mut g);
    assert_eq!(stats(&g, emry), (1, 2));
    assert_eq!(g.state.players[0].library.len(), 5);
    assert_eq!(g.object_view(artifact).zone, Zone::Graveyard);
    reject(&mut g, activate(emry, 0));
    g.state.objects[emry as usize].summoning_sick = false;
    branch(&mut g, activate(emry, 0));
    reject(&mut g, target(rival));
    reject(&mut g, target(wrong));
    aim(&mut g, Target::Card(artifact));
    pay(&mut g);
    assert!(g.object_view(emry).tapped);
    settle(&mut g);
    reject(&mut g, Action::AnnounceCast { card: other });
    let mut stale = g.clone();
    stale.move_object(artifact, Zone::Hand);
    stale.move_object(artifact, Zone::Graveyard);
    reject(&mut stale, Action::AnnounceCast { card: artifact });
    let mut later = g.clone();
    later.state.step = Step::End;
    pass_pair(&mut later);
    later.state.active = P0;
    later.state.priority = P0;
    later.state.step = Step::Main1;
    later.state.players[0].mana = [3; 6];
    reject(&mut later, Action::AnnounceCast { card: artifact });
    branch(&mut g, Action::AnnounceCast { card: artifact });
    assert_eq!(g.mana_payment_domain().unwrap().generic, 2);
    reject(&mut g, Action::PayCosts { payment: [0; 6] });
    pay(&mut g);
    settle(&mut g);
    assert!(g.on_battlefield(artifact));
}

#[test]
fn folio_gives_both_players_unlimited_hands_draws_for_double_x_and_mills_the_opponent() {
    let mut g = scenario(P0);
    let folio = put(&mut g, P0, "Folio of Fancies", Zone::Hand);
    cast(&mut g, folio, None);
    settle(&mut g);
    assert_eq!([P0, P1].map(|p| g.maximum_hand_size(p)), [None, None]);
    let mut zero = g.clone();
    act(&mut zero, activate(folio, 0));
    branch(&mut zero, Action::ChooseX { value: 0 });
    pay(&mut zero);
    settle(&mut zero);
    assert!(zero.object_view(folio).tapped);
    assert_eq!(zero.hand_count(P0), 0);
    act(&mut g, activate(folio, 0));
    branch(&mut g, Action::ChooseX { value: 2 });
    assert_eq!(g.mana_payment_domain().unwrap().generic, 4);
    pay(&mut g);
    settle(&mut g);
    assert_eq!([P0, P1].map(|p| g.hand_count(p)), [2, 2]);
    reject(&mut g, activate(folio, 1));
    g.untap_active_player();
    branch(&mut g, activate(folio, 1));
    branch(
        &mut g,
        Action::PayCosts {
            payment: [0, 1, 0, 0, 0, 2],
        },
    );
    put(&mut g, P1, "Island", Zone::Hand);
    settle(&mut g);
    assert_eq!(
        [P0, P1].map(|p| g.state.players[p.index()].library.len()),
        [6, 3]
    );
    g.move_object(folio, Zone::Exile);
    assert_eq!([P0, P1].map(|p| g.maximum_hand_size(p)), [Some(7), Some(7)]);
}

#[test]
fn frogify_replaces_types_color_stats_and_abilities_until_it_leaves() {
    let mut g = scenario(P0);
    let target = put(&mut g, P1, "Gingerbrute", Zone::Battlefield);
    let aura = put(&mut g, P0, "Frogify", Zone::Hand);
    g.add_counter(target, CounterKind::PlusOne, 1);
    cast(&mut g, aura, Some(Target::Card(target)));
    settle(&mut g);
    let frog = g.object_view(target);
    assert_eq!((frog.kinds, frog.colors), (1, 2));
    assert!(frog.has_subtype("Frog"));
    assert!(!frog.has_subtype("Golem") && !frog.has_subtype("Food"));
    assert_eq!(stats(&g, target), (2, 2));
    assert!(!frog.keywords.contains(Keywords::HASTE));
    act(&mut g, Action::Pass);
    reject(&mut g, activate(target, 0));
    g.grant_keyword_effects(&[target], g.object_ref(target), Keywords::FLYING);
    assert!(g.keywords(target).contains(Keywords::FLYING));
    g.move_object(aura, Zone::Hand);
    let old = g.object_view(target);
    assert_eq!((old.kinds, old.colors), (17, 0));
    assert!(old.has_subtype("Food") && old.has_subtype("Golem"));
    assert!(
        old.keywords
            .contains(Keywords::HASTE.union(Keywords::FLYING))
    );
    branch(&mut g, activate(target, 0));
}

#[test]
fn gadwick_draws_for_cast_x_and_taps_opposing_nonlands_for_blue_spells() {
    let mut g = scenario(P0);
    let gadwick = put(&mut g, P0, "Gadwick, the Wizened", Zone::Hand);
    let mut direct = g.clone();
    direct.move_object(gadwick, Zone::Battlefield);
    direct.prepare_triggers();
    settle(&mut direct);
    assert_eq!(direct.hand_count(P0), 0);
    act(&mut g, Action::AnnounceCast { card: gadwick });
    branch(&mut g, Action::ChooseX { value: 3 });
    branch(
        &mut g,
        Action::PayCosts {
            payment: [0, 3, 0, 0, 0, 3],
        },
    );
    settle(&mut g);
    assert_eq!(stats(&g, gadwick), (3, 3));
    assert_eq!(g.hand_count(P0), 3);
    let land = put(&mut g, P1, "Forest", Zone::Battlefield);
    let artifact = put(&mut g, P1, "Short Bow", Zone::Battlefield);
    let bear = put(&mut g, P0, "Bear Cub", Zone::Hand);
    cast(&mut g, bear, None);
    settle(&mut g);
    let blue = put(&mut g, P0, "Merfolk Secretkeeper", Zone::Hand);
    cast(&mut g, blue, None);
    reject(&mut g, target(bear));
    reject(&mut g, target(land));
    aim(&mut g, Target::Card(artifact));
    pass_pair(&mut g);
    assert!(g.object_view(artifact).tapped);
    assert_eq!(g.object_view(blue).zone, Zone::Stack);
    settle(&mut g);
}

#[test]
fn into_the_story_discounts_at_seven_opposing_graveyard_cards() {
    let mut g = scenario(P0);
    let card = put(&mut g, P0, "Into the Story", Zone::Hand);
    for _ in 0..7 {
        put(&mut g, P0, "Forest", Zone::Graveyard);
    }
    for count in 1..=8 {
        put(&mut g, P1, "Island", Zone::Graveyard);
        if count < 6 {
            continue;
        }
        let mut child = g.clone();
        branch(&mut child, Action::AnnounceCast { card });
        let price = child.mana_payment_domain().unwrap();
        assert_eq!(price.required, [0, 2, 0, 0, 0, 0]);
        assert_eq!(price.generic, if count < 7 { 5 } else { 2 });
        pay(&mut child);
        settle(&mut child);
        assert_eq!(child.hand_count(P0), 4);
    }
}

#[test]
fn magic_mirror_discounts_instants_and_sorceries_and_remembers_departed_knowledge() {
    let mut g = scenario(P0);
    let mirror = put(&mut g, P0, "The Magic Mirror", Zone::Hand);
    for name in ["Shock", "Divination", "Bear Cub", "Merfolk Secretkeeper"] {
        put(&mut g, P0, name, Zone::Graveyard);
    }
    put(&mut g, P1, "Shock", Zone::Graveyard);
    cast_exact(&mut g, mirror, None, [0, 3, 0, 0, 0, 4]);
    settle(&mut g);
    assert_eq!([P0, P1].map(|p| g.maximum_hand_size(p)), [None, Some(7)]);
    upkeep(&mut g, P1);
    assert!(g.state.stack.is_empty());
    for count in 1..=2 {
        upkeep(&mut g, P0);
        settle(&mut g);
        assert_eq!(g.counter_count(mirror, CounterKind::Knowledge), count);
        assert_eq!(g.hand_count(P0), if count == 1 { 1 } else { 3 });
    }
    upkeep(&mut g, P0);
    g.move_object(mirror, Zone::Graveyard);
    assert_eq!(g.maximum_hand_size(P0), Some(7));
    settle(&mut g);
    assert_eq!(g.hand_count(P0), 5);
}

#[test]
fn mantle_moves_and_steelgaze_grows_on_only_the_second_draw() {
    let mut g = scenario(P0);
    let mantle = put(&mut g, P0, "Mantle of Tides", Zone::Battlefield);
    let griffin = put(&mut g, P0, "Steelgaze Griffin", Zone::Battlefield);
    let ally = put(&mut g, P0, "Bear Cub", Zone::Battlefield);
    let rival = put(&mut g, P1, "Bear Cub", Zone::Battlefield);
    assert_eq!(stats(&g, griffin), (2, 4));
    assert!(g.keywords(griffin).contains(Keywords::FLYING));
    branch(&mut g, activate(mantle, 0));
    aim(&mut g, Target::Card(ally));
    assert_eq!(g.mana_payment_domain().unwrap().generic, 3);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, ally), (3, 4));
    g.draw(P0);
    g.prepare_triggers();
    assert!(g.state.stack.is_empty());
    g.draw(P0);
    g.prepare_triggers();
    assert_eq!(g.state.ordering_triggers.len(), 2);
    order(&mut g);
    reject(&mut g, target(rival));
    aim(&mut g, Target::Card(griffin));
    order(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, ally), (2, 2));
    assert_eq!(stats(&g, griffin), (5, 6));
    g.draw(P0);
    g.prepare_triggers();
    assert!(g.state.stack.is_empty());
    g.state.step = Step::End;
    pass_pair(&mut g);
    assert_eq!(stats(&g, griffin), (3, 6));
}

#[test]
fn midnight_clock_adds_mana_and_hours_then_recycles_only_its_controllers_cards() {
    let mut g = scenario(P0);
    let clock = put(&mut g, P0, "Midnight Clock", Zone::Battlefield);
    assert_colors(&mut g, clock, &[1]);
    g.state.players[0].mana = [0, 1, 0, 0, 0, 2];
    branch(&mut g, activate(clock, 1));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.counter_count(clock, CounterKind::Hour), 1);
    upkeep(&mut g, P0);
    settle(&mut g);
    assert_eq!(g.counter_count(clock, CounterKind::Hour), 2);
    g.add_counter(clock, CounterKind::Hour, 9);
    let hand = put(&mut g, P0, "Opt", Zone::Hand);
    let grave = put(&mut g, P0, "Bear Cub", Zone::Graveyard);
    let other = put(&mut g, P1, "Island", Zone::Graveyard);
    upkeep(&mut g, P1);
    pass_pair(&mut g);
    assert_eq!(g.counter_count(clock, CounterKind::Hour), 12);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.hand_count(P0), 1);
    branch(&mut g, Action::Pass);
    branch(&mut g, Action::Pass);
    settle(&mut g);
    assert_eq!(g.hand_count(P0), 7);
    assert_eq!(g.state.players[0].library.len(), 3);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 7);
    for id in [hand, grave] {
        assert!(matches!(g.object_view(id).zone, Zone::Hand | Zone::Library));
    }
    assert_eq!(g.object_view(other).zone, Zone::Graveyard);
    assert_eq!(g.object_view(clock).zone, Zone::Exile);
}

#[test]
fn mirrormade_can_decline_or_copy_an_artifact_or_an_aura() {
    let mut g = scenario(P0);
    let copy = put(&mut g, P0, "Mirrormade", Zone::Hand);
    let artifact = put(&mut g, P1, "Gingerbrute", Zone::Battlefield);
    let aura = put(&mut g, P1, "Pacifism", Zone::Battlefield);
    let target = put(&mut g, P0, "Bear Cub", Zone::Battlefield);
    let attached = put(&mut g, P0, "Hill Giant", Zone::Battlefield);
    g.state.objects[aura as usize].attached_to = Some(g.object_ref(attached));
    cast(&mut g, copy, None);
    pass_pair(&mut g);
    let pick = |id| Action::ChooseEntryCopy {
        object: Some(g.object_ref(id)),
    };
    let bad = pick(target);
    let as_artifact = pick(artifact);
    let as_aura = pick(aura);
    reject(&mut g, bad);
    let mut decline = g.clone();
    branch(&mut decline, Action::ChooseEntryCopy { object: None });
    settle(&mut decline);
    assert_eq!(decline.object_view(copy).name, "Mirrormade");
    let mut animate = g.clone();
    branch(&mut animate, as_artifact);
    settle(&mut animate);
    assert_eq!(animate.object_view(copy).name, "Gingerbrute");
    assert_eq!(stats(&animate, copy), (1, 1));
    assert!(animate.keywords(copy).contains(Keywords::HASTE));
    branch(&mut g, as_aura);
    let object = g.object_ref(target);
    branch(&mut g, Action::ChooseAuraAttachment { object });
    settle(&mut g);
    assert_eq!(g.object_view(copy).attached_to, Some(object));
    assert!(g.combat_restricted(target, true) && g.combat_restricted(target, false));
}

#[test]
fn mistford_turtle_grants_evasion_only_to_another_attacking_nonhuman() {
    let mut g = scenario(P0);
    let turtle = put(&mut g, P0, "Mistford River Turtle", Zone::Battlefield);
    let human = put(&mut g, P0, "Knight of the Keep", Zone::Battlefield);
    let bear = put(&mut g, P0, "Bear Cub", Zone::Battlefield);
    let idle = put(&mut g, P0, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut g, P1, "Bear Cub", Zone::Battlefield);
    assert_eq!(stats(&g, turtle), (1, 5));
    attack(&mut g, &[turtle, human, bear]);
    for id in [turtle, human, idle] {
        reject(&mut g, target(id));
    }
    aim(&mut g, Target::Card(bear));
    settle(&mut g);
    assert!(g.keywords(bear).contains(Keywords::CANT_BE_BLOCKED));
    pass_pair(&mut g);
    reject(
        &mut g,
        Action::Block {
            attacker: bear,
            blocker: foe,
        },
    );
    branch(
        &mut g,
        Action::Block {
            attacker: human,
            blocker: foe,
        },
    );
    act(&mut g, Action::FinishBlockers);
    g.state.step = Step::End;
    pass_pair(&mut g);
    assert!(!g.keywords(bear).contains(Keywords::CANT_BE_BLOCKED));
}

#[test]
fn moonlit_scavengers_recheck_the_artifact_or_enchantment_before_bouncing() {
    let mut g = scenario(P0);
    let card = put(&mut g, P0, "Moonlit Scavengers", Zone::Hand);
    let own = put(&mut g, P0, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut g, P1, "Bear Cub", Zone::Battlefield);
    put(&mut g, P1, "Short Bow", Zone::Battlefield);
    let mut absent = g.clone();
    cast(&mut absent, card, None);
    settle(&mut absent);
    assert!(absent.on_battlefield(foe));
    for name in ["Short Bow", "Fortifying Provisions"] {
        let mut child = g.clone();
        let enabler = put(&mut child, P0, name, Zone::Battlefield);
        cast(&mut child, card, None);
        pass_pair(&mut child);
        assert_eq!(stats(&child, card).0, 4);
        reject(&mut child, target(own));
        aim(&mut child, Target::Card(foe));
        let mut stale = child.clone();
        stale.move_object(enabler, Zone::Graveyard);
        settle(&mut stale);
        assert!(stale.on_battlefield(foe));
        settle(&mut child);
        assert_eq!(child.object_view(foe).zone, Zone::Hand);
    }
}

#[test]
fn mystical_dispute_discounts_blue_targets_and_accepts_the_opponents_payment() {
    for (name, cost) in [("Divination", 0), ("Bear Cub", 2)] {
        let mut g = scenario(P1);
        let spell = put(&mut g, P1, name, Zone::Hand);
        let dispute = put(&mut g, P0, "Mystical Dispute", Zone::Hand);
        cast(&mut g, spell, None);
        act(&mut g, Action::Pass);
        act(&mut g, Action::AnnounceCast { card: dispute });
        aim(&mut g, Target::Spell(spell));
        let price = g.mana_payment_domain().unwrap();
        assert_eq!((price.generic, price.required), (cost, [0, 1, 0, 0, 0, 0]));
        branch(
            &mut g,
            Action::PayCosts {
                payment: [0, 1, 0, 0, 0, cost],
            },
        );
        pass_pair(&mut g);
        assert_eq!(g.actor(), Some(P1));
        let mut decline = g.clone();
        branch(&mut decline, Action::DeclineResolutionMana);
        settle(&mut decline);
        assert_eq!(decline.object_view(spell).zone, Zone::Graveyard);
        assert_eq!(decline.hand_count(P1), 0);
        reject(
            &mut g,
            Action::PayResolutionMana {
                payment: [0, 0, 0, 0, 0, 2],
            },
        );
        branch(
            &mut g,
            Action::PayResolutionMana {
                payment: [0, 0, 0, 0, 0, 3],
            },
        );
        assert_eq!(g.object_view(spell).zone, Zone::Stack);
        settle(&mut g);
        if cost == 0 {
            assert_eq!(g.hand_count(P1), 2);
        } else {
            assert!(g.on_battlefield(spell));
        }
    }
}

#[test]
fn apprentice_mills_before_scrying_and_adamant_vision_draws_before_scrying() {
    let mut g = scenario(P0);
    let apprentice = put(&mut g, P0, "Overwhelmed Apprentice", Zone::Hand);
    cast(&mut g, apprentice, None);
    pass_pair(&mut g);
    pass_pair(&mut g);
    assert_eq!(g.state.players[1].library.len(), 6);
    assert_eq!(stats(&g, apprentice), (1, 2));
    scry(&mut g, 2);
    let vision = put(&mut g, P0, "Unexplained Vision", Zone::Hand);
    for blue in [2, 3] {
        let mut child = g.clone();
        cast_exact(&mut child, vision, None, [0, blue, 0, 0, 0, 5 - blue]);
        pass_pair(&mut child);
        assert_eq!(child.hand_count(P0), 3);
        assert_eq!(child.state.players[0].library.len(), 5);
        if blue == 3 {
            scry(&mut child, 3);
        } else {
            assert!(child.observe(P0).library_choice.is_none());
        }
        assert_eq!(child.object_view(vision).zone, Zone::Graveyard);
    }
}

#[test]
fn sage_loots_optionally_for_itself_and_nonhumans_while_tome_raider_always_draws() {
    let mut g = scenario(P0);
    let sage = put(&mut g, P0, "Sage of the Falls", Zone::Hand);
    let human = put(&mut g, P0, "Knight of the Keep", Zone::Hand);
    let raider = put(&mut g, P0, "Tome Raider", Zone::Hand);
    let spare = put(&mut g, P0, "Bear Cub", Zone::Hand);
    let mut blocked = g.clone();
    put(&mut blocked, P1, "Mornsong Aria", Zone::Battlefield);
    cast(&mut blocked, sage, None);
    pass_pair(&mut blocked);
    pass_pair(&mut blocked);
    assert_eq!(blocked.state.pending, Pending::Priority);
    reject(&mut blocked, Action::ChooseOptional { accept: true });
    assert_eq!(blocked.hand_count(P0), 3);
    assert_eq!(blocked.object_view(spare).zone, Zone::Hand);
    assert_eq!(blocked.state.players[0].library.len(), 8);

    cast(&mut g, sage, None);
    pass_pair(&mut g);
    pass_pair(&mut g);
    assert_eq!(stats(&g, sage), (2, 5));
    let mut decline = g.clone();
    branch(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(decline.state.players[0].library.len(), 8);
    branch(&mut g, Action::ChooseOptional { accept: true });
    assert_eq!(g.hand_count(P0), 4);
    branch(&mut g, Action::Discard { card: spare });
    settle(&mut g);
    assert_eq!(g.object_view(spare).zone, Zone::Graveyard);
    cast(&mut g, human, None);
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    let rival = put(&mut g, P1, "Bear Cub", Zone::Hand);
    g.move_object(rival, Zone::Battlefield);
    g.prepare_triggers();
    assert!(g.state.stack.is_empty());
    cast(&mut g, raider, None);
    pass_pair(&mut g);
    assert_eq!(g.state.ordering_triggers.len(), 2);
    order(&mut g);
    assert_eq!(stats(&g, raider), (1, 1));
    assert!(g.keywords(raider).contains(Keywords::FLYING));
    for _ in 0..2 {
        pass_pair(&mut g);
        if g.legal_actions()
            .contains(&Action::ChooseOptional { accept: false })
        {
            branch(&mut g, Action::ChooseOptional { accept: false });
        }
    }
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 2);
}

#[test]
fn so_tiny_tracks_the_enchanted_creatures_controllers_graveyard() {
    let mut g = scenario(P0);
    let host = put(&mut g, P1, "Hill Giant", Zone::Battlefield);
    let other = put(&mut g, P0, "Bear Cub", Zone::Hand);
    let tiny = put(&mut g, P0, "So Tiny", Zone::Hand);
    for _ in 0..6 {
        put(&mut g, P1, "Island", Zone::Graveyard);
    }
    cast(&mut g, other, None);
    cast(&mut g, tiny, Some(Target::Card(host)));
    settle(&mut g);
    assert_eq!(stats(&g, host), (1, 3));
    let seventh = put(&mut g, P1, "Island", Zone::Graveyard);
    assert_eq!(stats(&g, host), (-3, 3));
    let mut changed = g.clone();
    changed.record_control(changed.object_ref(host), P0, None);
    assert_eq!(stats(&changed, host), (1, 3));
    g.move_object(seventh, Zone::Exile);
    assert_eq!(stats(&g, host), (1, 3));
}

#[test]
fn stolen_by_the_fae_requires_exact_mana_value_and_a_live_target() {
    let mut g = scenario(P0);
    let stolen = put(&mut g, P0, "Stolen by the Fae", Zone::Hand);
    let victim = put(&mut g, P1, "Bear Cub", Zone::Battlefield);
    let large = put(&mut g, P1, "Hill Giant", Zone::Battlefield);
    let small = put(&mut g, P1, "Llanowar Elves", Zone::Battlefield);
    branch(&mut g, Action::AnnounceCast { card: stolen });
    branch(&mut g, Action::ChooseX { value: 2 });
    reject(&mut g, target(small));
    reject(&mut g, target(large));
    aim(&mut g, Target::Card(victim));
    branch(
        &mut g,
        Action::PayCosts {
            payment: [0, 2, 0, 0, 0, 2],
        },
    );
    let mut stale = g.clone();
    stale.move_object(victim, Zone::Graveyard);
    settle(&mut stale);
    assert!(tokens(&stale, P0).is_empty());
    settle(&mut g);
    assert_eq!(g.object_view(victim).zone, Zone::Hand);
    let faeries = tokens(&g, P0);
    assert_eq!(faeries.len(), 2);
    for faerie in faeries {
        assert_eq!((faerie.colors, stats(&g, faerie.id)), (2, (1, 1)));
        assert!(faerie.has_subtype("Faerie") && faerie.keywords.contains(Keywords::FLYING));
    }
}

#[test]
fn syr_elenora_draws_counts_her_hand_and_taxes_only_opposing_spells() {
    let mut g = scenario(P0);
    let elenora = put(&mut g, P0, "Syr Elenora, the Discerning", Zone::Hand);
    let own = put(&mut g, P0, "Unsummon", Zone::Hand);
    let enemy = put(&mut g, P1, "Unsummon", Zone::Hand);
    let bear = put(&mut g, P0, "Bear Cub", Zone::Battlefield);
    cast(&mut g, elenora, None);
    settle(&mut g);
    assert_eq!(g.hand_count(P0), 2);
    assert_eq!(stats(&g, elenora), (2, 4));
    let mut friendly = g.clone();
    act(&mut friendly, Action::AnnounceCast { card: own });
    aim(&mut friendly, Target::Card(elenora));
    assert_eq!(friendly.mana_payment_domain().unwrap().generic, 0);
    pay(&mut friendly);
    assert_eq!(stats(&friendly, elenora), (1, 4));
    act(&mut g, Action::Pass);
    branch(&mut g, Action::AnnounceCast { card: enemy });
    let mut other = g.clone();
    aim(&mut other, Target::Card(bear));
    assert_eq!(other.mana_payment_domain().unwrap().generic, 0);
    aim(&mut g, Target::Card(elenora));
    assert_eq!(g.mana_payment_domain().unwrap().generic, 2);
    reject(
        &mut g,
        Action::PayCosts {
            payment: [0, 1, 0, 0, 0, 0],
        },
    );
    branch(
        &mut g,
        Action::PayCosts {
            payment: [0, 1, 0, 0, 0, 2],
        },
    );
    settle(&mut g);
    assert_eq!(g.object_view(elenora).zone, Zone::Hand);
}

#[test]
fn pumpkin_draws_on_a_live_bounce_and_adds_food_only_with_adamant() {
    for blue in [2, 3] {
        let mut g = scenario(P0);
        let pumpkin = put(&mut g, P0, "Turn into a Pumpkin", Zone::Hand);
        let land = put(&mut g, P1, "Island", Zone::Battlefield);
        let relic = put(&mut g, P1, "Short Bow", Zone::Battlefield);
        let bear = put(&mut g, P0, "Bear Cub", Zone::Battlefield);
        branch(&mut g, Action::AnnounceCast { card: pumpkin });
        reject(&mut g, target(land));
        assert!(g.legal_actions().contains(&target(bear)));
        aim(&mut g, Target::Card(relic));
        branch(
            &mut g,
            Action::PayCosts {
                payment: [0, blue, 0, 0, 0, 4 - blue],
            },
        );
        let mut stale = g.clone();
        stale.move_object(relic, Zone::Exile);
        settle(&mut stale);
        assert_eq!(stale.hand_count(P0), 0);
        assert!(tokens(&stale, P0).is_empty());
        settle(&mut g);
        assert_eq!(g.object_view(relic).zone, Zone::Hand);
        assert_eq!(g.hand_count(P0), 1);
        let made = tokens(&g, P0);
        assert_eq!(made.len(), usize::from(blue == 3));
        assert!(made.iter().all(|o| o.has_subtype("Food")));
    }
}

#[test]
fn gargoyle_mills_each_player_and_checks_different_attack_and_block_conditions() {
    let mut g = scenario(P0);
    let card = put(&mut g, P0, "Vantress Gargoyle", Zone::Battlefield);
    let foe = put(&mut g, P1, "Bear Cub", Zone::Battlefield);
    assert_eq!(stats(&g, card), (5, 4));
    assert!(g.keywords(card).contains(Keywords::FLYING));
    for _ in 0..6 {
        put(&mut g, P1, "Island", Zone::Graveyard);
    }
    for _ in 0..3 {
        put(&mut g, P0, "Island", Zone::Hand);
    }
    assert!(g.combat_restricted(card, true));
    assert!(g.combat_restricted(card, false));
    branch(&mut g, activate(card, 0));
    pay(&mut g);
    settle(&mut g);
    assert!(g.object_view(card).tapped);
    assert_eq!(
        [P0, P1].map(|p| g.state.players[p.index()].library.len()),
        [7, 7]
    );
    g.untap_active_player();
    assert!(!g.combat_restricted(card, true));
    assert!(g.combat_restricted(card, false));
    let mut attack_turn = g.clone();
    attack(&mut attack_turn, &[card]);
    g.state.active = P1;
    g.state.priority = P1;
    attack(&mut g, &[foe]);
    pass_pair(&mut g);
    let block = Action::Block {
        attacker: foe,
        blocker: card,
    };
    reject(&mut g, block.clone());
    put(&mut g, P0, "Forest", Zone::Hand);
    branch(&mut g, block);
}

#[test]
fn vantress_paladin_enters_with_a_counter_only_for_three_blue() {
    for blue in [2, 3, 4] {
        let mut g = scenario(P0);
        let card = put(&mut g, P0, "Vantress Paladin", Zone::Hand);
        cast_exact(&mut g, card, None, [0, blue, 0, 0, 0, 4 - blue]);
        settle(&mut g);
        assert_eq!(
            g.counter_count(card, CounterKind::PlusOne),
            u64::from(blue >= 3)
        );
        assert_eq!(stats(&g, card), if blue >= 3 { (3, 3) } else { (2, 2) });
        assert!(g.keywords(card).contains(Keywords::FLYING));
    }
}

#[test]
fn wishful_merfolk_becomes_a_human_without_defender_until_cleanup() {
    let mut g = scenario(P0);
    let card = put(&mut g, P0, "Wishful Merfolk", Zone::Battlefield);
    let check = |game: &Game, human: bool| {
        let creature = game.object_view(card);
        assert_eq!(stats(game, card), (3, 2));
        assert_eq!(creature.has_subtype("Human"), human);
        assert_eq!(creature.has_subtype("Merfolk"), !human);
        assert_eq!(creature.keywords.contains(Keywords::DEFENDER), !human);
        let mut attacks = game.clone();
        attacks.state.step = Step::Attackers;
        attacks.state.pending = Pending::Attackers;
        attacks.state.active = P0;
        attacks.state.priority = P0;
        assert_eq!(
            attacks.legal_actions().contains(&Action::Attack { card }),
            human
        );
    };
    check(&g, false);
    branch(&mut g, activate(card, 0));
    branch(
        &mut g,
        Action::PayCosts {
            payment: [0, 1, 0, 0, 0, 1],
        },
    );
    settle(&mut g);
    check(&g, true);
    g.state.step = Step::End;
    pass_pair(&mut g);
    check(&g, false);
}

#[test]
fn witching_well_scries_on_entry_and_sacrifices_for_two_cards() {
    let mut g = scenario(P0);
    let well = put(&mut g, P0, "Witching Well", Zone::Hand);
    cast(&mut g, well, None);
    pass_pair(&mut g);
    pass_pair(&mut g);
    scry(&mut g, 2);
    assert_eq!(g.hand_count(P0), 0);
    branch(&mut g, activate(well, 0));
    reject(
        &mut g,
        Action::PayCosts {
            payment: [0, 1, 0, 0, 0, 2],
        },
    );
    branch(
        &mut g,
        Action::PayCosts {
            payment: [0, 1, 0, 0, 0, 3],
        },
    );
    assert_eq!(g.object_view(well).zone, Zone::Graveyard);
    assert_eq!(g.hand_count(P0), 0);
    settle(&mut g);
    assert_eq!(g.hand_count(P0), 2);
}
