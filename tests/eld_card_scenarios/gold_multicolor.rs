//! Gold spells, permanents and planeswalkers before the hybrid cycle.
use crate::gold_support::*;

#[test]
fn dance_checks_both_x_limits_and_animates_an_entire_group_only_from_six() {
    let mut g = scenario(P);
    let artifact = put(&mut g, P, "Swiftfoot Boots", Zone::Graveyard);
    let enchantment = put(&mut g, P, "Improbable Alliance", Zone::Graveyard);
    let aura = put(&mut g, P, "Tall as a Beanstalk", Zone::Graveyard);
    let expensive = put(&mut g, P, "The Great Henge", Zone::Graveyard);
    let foreign = put(&mut g, Q, "Swiftfoot Boots", Zone::Graveyard);
    let card = hand(&mut g, "Dance of the Manse");
    act(&mut g, Action::AnnounceCast { card });
    for x in [0, 1, 5, 6] {
        let mut child = g.clone();
        branch(&mut child, Action::ChooseX { value: x });
        if x > 1 {
            for id in [aura, expensive, foreign] {
                reject(&mut child, target(id));
            }
            branch(&mut child, target(artifact));
            reject(&mut child, target(artifact));
            branch(&mut child, target(enchantment));
        } else {
            reject(&mut child, target(artifact));
        }
        if child.legal_actions().contains(&Action::FinishTargets) {
            act(&mut child, Action::FinishTargets);
        }
        payment(&mut child, [1, 1, 0, 0, 0, x]);
        pass_pair(&mut child);
        for _ in 0..3 {
            if !matches!(child.state.pending, Pending::EntryTimestamp { .. }) {
                break;
            }
            choose(&mut child, |a| {
                matches!(a, Action::ChooseEntryTimestamp { .. })
            });
        }
        settle(&mut child);
        for id in [aura, expensive, foreign] {
            assert_eq!(child.object_view(id).zone, Zone::Graveyard);
        }
        for (id, kind) in [(artifact, 16), (enchantment, 32)] {
            assert_eq!(child.on_battlefield(id), x > 1);
            if x > 1 {
                assert_eq!(child.object_view(id).kinds, kind | u16::from(x >= 6));
                if x >= 6 {
                    assert_eq!(stats(&child, id), (4, 4));
                }
            }
        }
        if x >= 6 {
            finish_turn(&mut child);
            assert_eq!(stats(&child, enchantment), (4, 4));
        }
    }
}

#[test]
fn doom_foretold_uses_the_active_players_sacrifice_and_only_falls_back_if_impossible() {
    for active in [P, Q] {
        let mut g = scenario(P);
        let doom = field(&mut g, "Doom Foretold");
        let land = put(&mut g, active, "Forest", Zone::Battlefield);
        let token = spawn(
            &mut g,
            active,
            Card::from_catalogue_id(5246),
            Zone::Battlefield,
        );
        let bear = put(&mut g, active, "Bear Cub", Zone::Battlefield);
        let other = put(&mut g, active.other(), "Hill Giant", Zone::Battlefield);
        upkeep(&mut g, active);
        pass_pair(&mut g);
        assert_eq!(g.actor(), Some(active));
        for forbidden in [land, token, other] {
            let object = g.object_ref(forbidden);
            reject(&mut g, Action::Sacrifice { object });
        }
        sacrifice(&mut g, bear);
        settle(&mut g);
        assert!(g.on_battlefield(doom));
        assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
        assert_eq!(g.state.players[active.index()].life, 20);
        assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
    }
    let mut g = scenario(P);
    let doom = field(&mut g, "Doom Foretold");
    put(&mut g, Q, "Forest", Zone::Battlefield);
    spawn(&mut g, Q, Card::from_catalogue_id(5246), Zone::Battlefield);
    let card = put(&mut g, Q, "Bear Cub", Zone::Hand);
    put(&mut g, Q, "Island", Zone::Hand);
    upkeep(&mut g, Q);
    pass_pair(&mut g);
    branch(&mut g, Action::Discard { card });
    settle(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    assert_eq!(g.state.players[1].life, 18);
    assert_eq!(g.state.players[0].life, 22);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    let [knight] = our_tokens(&g, "Knight")[..] else {
        panic!("expected one Knight")
    };
    assert_eq!(stats(&g, knight), (2, 2));
    assert_eq!(g.object_view(knight).colors, 1);
    assert!(g.keywords(knight).contains(Keywords::VIGILANCE));
    assert_eq!(g.object_view(doom).zone, Zone::Graveyard);
}

#[test]
fn drown_checks_the_targets_controller_at_selection_and_resolution_in_both_modes() {
    let mut g = scenario(Q);
    let first = put(&mut g, Q, "Island", Zone::Graveyard);
    put(&mut g, Q, "Mountain", Zone::Graveyard);
    let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let big = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let me = field(&mut g, "Bear Cub");
    let spell = put(&mut g, Q, "Bear Cub", Zone::Hand);
    cast(&mut g, spell, None);
    act(&mut g, Action::Pass);
    let card = hand(&mut g, "Drown in the Loch");
    act(&mut g, Action::AnnounceCast { card });
    for (mode, what, id) in [
        (0, Target::Spell(spell), spell),
        (1, Target::Card(bear), bear),
    ] {
        let mut child = g.clone();
        branch(&mut child, Action::ChooseMode { mode });
        for wrong in [me, big] {
            reject(&mut child, target(wrong));
        }
        aim(&mut child, what);
        payment(&mut child, [0, 1, 1, 0, 0, 0]);
        let mut stale = child.clone();
        stale.move_object(first, Zone::Exile);
        settle(&mut stale);
        assert!(stale.on_battlefield(id));
        settle(&mut child);
        assert_eq!(child.object_view(id).zone, Zone::Graveyard);
    }
}

#[test]
fn escape_grants_one_extra_land_now_but_keeps_the_other_cards_through_the_next_turn() {
    let mut g = scenario(P);
    let below = put(&mut g, P, "Island", Zone::Library);
    let ids = ["Bear Cub", "Island", "Mountain", "Swamp", "Hill Giant"]
        .map(|name| put(&mut g, P, name, Zone::Library));
    paid(&mut g, "Escape to the Wilds", [0, 0, 0, 1, 1, 3]);
    settle(&mut g);
    assert_eq!(g.top_library_card(P), Some(below));
    for id in ids {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    for card in [ids[1], ids[2]] {
        branch(&mut g, Action::PlayLand { card });
    }
    reject(&mut g, Action::PlayLand { card: ids[3] });
    finish_turn(&mut g);
    finish_turn(&mut g);
    g.begin_step(Step::Main1);
    g.state.players[0].mana = [8; 6];
    act(&mut g, Action::PlayLand { card: ids[3] });
    let hand_land = hand(&mut g, "Forest");
    reject(&mut g, Action::PlayLand { card: hand_land });
    act(&mut g, Action::AnnounceExile { card: ids[0] });
    pay(&mut g);
    settle(&mut g);
    assert!(g.on_battlefield(ids[0]));
    finish_turn(&mut g);
    finish_turn(&mut g);
    g.begin_step(Step::Main1);
    g.state.players[0].mana = [8; 6];
    reject(&mut g, Action::AnnounceExile { card: ids[4] });
}

#[test]
fn elder_and_pixie_count_distinct_controlled_colors_and_offer_exact_mana() {
    let mut g = scenario(P);
    let elder = summon(&mut g, "Faeburrow Elder");
    assert!(g.keywords(elder).contains(Keywords::VIGILANCE));
    assert_eq!(stats(&g, elder), (2, 2));
    let gw = [1, 0, 0, 0, 1, 0];
    reject(&mut g, mana(elder, 0, gw));
    g.state.objects[elder as usize].summoning_sick = false;
    branch(&mut g.clone(), mana(elder, 0, gw));
    put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    field(&mut g, "Bear Cub");
    assert_eq!(stats(&g, elder), (2, 2));
    let pixie = summon(&mut g, "Maraleaf Pixie");
    assert!(g.keywords(pixie).contains(Keywords::FLYING));
    assert_eq!(stats(&g, pixie), (2, 2));
    assert_eq!(stats(&g, elder), (3, 3));
    reject(&mut g, mana(pixie, 0, BLUE));
    g.state.objects[pixie as usize].summoning_sick = false;
    g.state.players[0].mana = [0; 6];
    reject(&mut g, mana(elder, 0, gw));
    let bant = [1, 1, 0, 0, 1, 0];
    branch(&mut g, mana(elder, 0, bant));
    assert_eq!(g.state.players[0].mana, bant);
    reject(&mut g, mana(pixie, 0, [1, 0, 0, 0, 0, 0]));
    for color in [GREEN, BLUE] {
        let mut child = g.clone();
        branch(&mut child, mana(pixie, 0, color));
        assert!(child.object_view(pixie).tapped);
        assert_eq!(
            child.state.players[0].mana,
            std::array::from_fn(|i| bant[i] + color[i])
        );
    }
}

#[test]
fn garruk_wolves_track_control_on_death_and_the_emblem_survives_garruk() {
    let mut g = scenario(P);
    let card = summon(&mut g, "Garruk, Cursed Huntsman");
    let loyalty = |g: &Game| g.counter_count(card, CounterKind::Loyalty);
    assert_eq!(loyalty(&g), 5);
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let mut destroy = g.clone();
    use_ability(&mut destroy, card, 1, Some(Target::Card(enemy)));
    assert_eq!(loyalty(&destroy), 2);
    settle(&mut destroy);
    assert_eq!(destroy.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(destroy.state.players[0].cards_drawn_this_turn, 1);
    reject(&mut g, activate(card, 2));
    use_ability(&mut g, card, 0, None);
    settle(&mut g);
    let wolves = our_tokens(&g, "Wolf");
    assert_eq!(wolves.len(), 2);
    for &wolf in &wolves {
        assert_eq!(stats(&g, wolf), (2, 2));
        assert_eq!(g.object_view(wolf).colors, 20);
    }
    let ally = summon(&mut g, "Garruk, Unleashed");
    assert_eq!(g.counter_count(ally, CounterKind::Loyalty), 4);
    let other = put(&mut g, Q, "Garruk, Cursed Huntsman", Zone::Battlefield);
    g.add_counter(other, CounterKind::Loyalty, 5);
    let kill = hand(&mut g, "Shock");
    cast(&mut g, kill, Some(Target::Card(wolves[0])));
    settle(&mut g);
    assert_eq!(loyalty(&g), 6);
    assert_eq!(g.counter_count(ally, CounterKind::Loyalty), 5);
    assert_eq!(g.counter_count(other, CounterKind::Loyalty), 5);
    reject(&mut g, activate(card, 2));
    finish_turn(&mut g);
    finish_turn(&mut g);
    g.begin_step(Step::Main1);
    g.state.players[0].mana = [8; 6];
    use_ability(&mut g, card, 2, None);
    settle(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    let entrant = summon(&mut g, "Bear Cub");
    for id in [wolves[1], entrant] {
        assert_eq!(stats(&g, id), (5, 5));
        assert!(g.keywords(id).contains(Keywords::TRAMPLE));
    }
    assert_eq!(stats(&g, enemy), (3, 3));
}

#[test]
fn grumgully_adds_to_other_nonhuman_entry_counters_including_tokens() {
    let mut g = scenario(P);
    let source = summon(&mut g, "Grumgully, the Generous");
    let human = summon(&mut g, "Garenbrig Squire");
    assert_eq!(stats(&g, source), (3, 3));
    assert_eq!(stats(&g, human), (2, 2));
    let paladin = paid(&mut g, "Garenbrig Paladin", [0, 0, 0, 0, 3, 2]);
    settle(&mut g);
    assert_eq!(g.counter_count(paladin, CounterKind::PlusOne), 2);
    g.state.players[0].mana = [8; 6];
    let quarry = hand(&mut g, "Wolf's Quarry");
    cast(&mut g, quarry, None);
    settle(&mut g);
    let boars = our_tokens(&g, "Boar");
    assert_eq!(boars.len(), 3);
    for boar in boars {
        assert_eq!(g.counter_count(boar, CounterKind::PlusOne), 1);
    }
}

#[test]
fn alliance_creates_one_flying_faerie_for_the_second_draw_even_on_the_other_turn() {
    for active in [P, Q] {
        let mut g = scenario(active);
        let card = field(&mut g, "Improbable Alliance");
        if active == Q {
            act(&mut g, Action::Pass);
        }
        g.draw_many(P, 1);
        assert!(our_tokens(&g, "Faerie").is_empty());
        let top = put(&mut g, P, "Island", Zone::Library);
        act(&mut g, activate(card, 0));
        payment(&mut g, [0, 1, 0, 1, 0, 4]);
        pass_pair(&mut g);
        assert_eq!(g.object_view(top).zone, Zone::Hand);
        branch(&mut g, Action::Discard { card: top });
        settle(&mut g);
        let [faerie] = our_tokens(&g, "Faerie")[..] else {
            panic!("expected one Faerie")
        };
        assert_eq!(stats(&g, faerie), (1, 1));
        assert_eq!(g.object_view(faerie).colors, 2);
        assert!(g.keywords(faerie).contains(Keywords::FLYING));
        g.draw_many(P, 1);
        g.prepare_triggers();
        settle(&mut g);
        assert_eq!(our_tokens(&g, "Faerie"), [faerie]);
    }
}

#[test]
fn veterans_boost_only_the_other_knights_on_their_side() {
    let mut g = scenario(P);
    let knight = field(&mut g, "Maraleaf Rider");
    let nonknight = field(&mut g, "Garenbrig Squire");
    let enemy = put(&mut g, Q, "Maraleaf Rider", Zone::Battlefield);
    let first = summon(&mut g, "Inspiring Veteran");
    assert_eq!(stats(&g, first), (2, 2));
    assert_eq!(stats(&g, knight), (4, 2));
    assert_eq!(stats(&g, nonknight), (2, 2));
    assert_eq!(stats(&g, enemy), (3, 1));
    let second = summon(&mut g, "Inspiring Veteran");
    for veteran in [first, second] {
        assert_eq!(stats(&g, veteran), (3, 3));
    }
    assert_eq!(stats(&g, knight), (5, 3));
    g.move_object(first, Zone::Hand);
    assert_eq!(stats(&g, knight), (4, 2));
}

#[test]
fn serpent_distinguishes_land_types_and_returns_only_with_a_surviving_graveyard_target() {
    let mut g = scenario(P);
    g.state.step = Step::End;
    let serpent = summon(&mut g, "Lochmere Serpent");
    assert_eq!(stats(&g, serpent), (7, 7));
    assert!(g.keywords(serpent).contains(Keywords::FLASH));
    let island = field(&mut g, "Island");
    let swamp = field(&mut g, "Swamp");
    let foe = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    for (ability, correct, wrong, cost) in [
        (1, swamp, island, [0, 0, 1, 0, 0, 0]),
        (0, island, swamp, BLUE),
    ] {
        act(&mut g, activate(serpent, ability));
        let object = g.object_ref(wrong);
        reject(&mut g, Action::ChooseAdditionalCost { object });
        offer(&mut g, correct);
        payment(&mut g, cost);
        assert_eq!(g.object_view(correct).zone, Zone::Graveyard);
        settle(&mut g);
    }
    assert_eq!(g.state.players[0].life, 21);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    let mut combat = g.clone();
    combat.state.objects[serpent as usize].summoning_sick = false;
    attack(&mut combat, &[serpent]);
    pass_pair(&mut combat);
    reject(
        &mut combat,
        Action::Block {
            attacker: serpent,
            blocker: foe,
        },
    );
    g.move_object(serpent, Zone::Graveyard);
    let targets = [(); 5].map(|_| put(&mut g, Q, "Forest", Zone::Graveyard));
    reject(&mut g, activate(serpent, 2));
    g.state.step = Step::Main1;
    act(&mut g, activate(serpent, 2));
    reject(&mut g, target(island));
    for &id in &targets {
        reject(&mut g, Action::FinishTargets);
        act(&mut g, target(id));
    }
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    payment(&mut g, [0, 1, 1, 0, 0, 0]);
    for missing in [0, 1, 5] {
        let mut child = g.clone();
        for &id in &targets[..missing] {
            child.move_object(id, Zone::Hand);
        }
        settle(&mut child);
        for &id in &targets[missing..] {
            assert_eq!(child.object_view(id).zone, Zone::Exile);
        }
        assert_eq!(
            child.object_view(serpent).zone,
            if missing == 5 {
                Zone::Graveyard
            } else {
                Zone::Hand
            }
        );
    }
}

#[test]
fn thief_creates_food_makes_a_permanent_elk_and_exchanges_only_a_legal_pair() {
    let mut g = scenario(P);
    let oko = summon(&mut g, "Oko, Thief of Crowns");
    assert_eq!(g.counter_count(oko, CounterKind::Loyalty), 4);
    let artifact = field(&mut g, "Swiftfoot Boots");
    let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let big = put(&mut g, Q, "Shivan Dragon", Zone::Battlefield);
    let mut make = g.clone();
    use_ability(&mut make, oko, 0, None);
    settle(&mut make);
    assert_eq!(our_tokens(&make, "Food").len(), 1);
    assert_eq!(make.counter_count(oko, CounterKind::Loyalty), 6);
    for target in [artifact, big] {
        let mut elk = g.clone();
        use_ability(&mut elk, oko, 1, Some(Target::Card(target)));
        settle(&mut elk);
        assert_eq!(elk.counter_count(oko, CounterKind::Loyalty), 5);
        elk.move_object(oko, Zone::Graveyard);
        finish_turn(&mut elk);
        let view = elk.object_view(target);
        assert_eq!(
            (view.colors, view.kinds, view.power, view.toughness),
            (16, 1, 3, 3)
        );
        assert!(view.has_subtype("Elk"));
        assert!(!view.has_subtype("Dragon") && !view.has_subtype("Equipment"));
        assert!(!view.keywords.contains(Keywords::FLYING));
    }
    reject(&mut g, activate(oko, 2));
    g.add_counter(oko, CounterKind::Loyalty, 1);
    act(&mut g, activate(oko, 2));
    reject(&mut g, target(bear));
    act(&mut g, target(artifact));
    reject(&mut g, target(big));
    aim(&mut g, Target::Card(bear));
    pay(&mut g);
    assert_eq!(g.object_view(oko).zone, Zone::Graveyard);
    let mut stale = g.clone();
    stale.move_object(artifact, Zone::Hand);
    settle(&mut stale);
    assert_eq!(stale.object_view(bear).controller, Q);
    let mut too_large = g.clone();
    too_large.add_counter(bear, CounterKind::PlusOne, 2);
    settle(&mut too_large);
    assert_eq!(too_large.object_view(artifact).controller, P);
    assert_eq!(too_large.object_view(bear).controller, Q);
    settle(&mut g);
    assert_eq!(g.object_view(artifact).controller, Q);
    assert_eq!(g.object_view(bear).controller, P);
}

#[test]
fn merriment_announces_the_random_mode_before_responses_and_only_its_rogue_needs_a_target() {
    for (seed, mode, subtype, body, keyword) in [
        (3, 0, "Warrior", (3, 1), Keywords::TRAMPLE),
        (0, 1, "Cleric", (2, 1), Keywords::LIFELINK),
        (1, 2, "Rogue", (1, 2), Keywords::NONE),
    ] {
        let mut g = scenario(P);
        field(&mut g, "Outlaws' Merriment");
        let mut away = g.clone();
        upkeep(&mut away, Q);
        assert!(away.state.stack.is_empty());
        g.state.rng.0 = seed;
        upkeep(&mut g, P);
        for player in [P, Q] {
            assert_eq!(g.observe(player).stack[0].mode, Some(mode));
        }
        let rng = g.state.rng;
        reject(&mut g, Action::ChooseMode { mode });
        branch(&mut g, Action::Pass);
        branch(&mut g, Action::Pass);
        let [token] = our_tokens(&g, "Human")[..] else {
            panic!("expected one Human")
        };
        let view = g.object_view(token);
        assert_eq!(view.colors, 9);
        assert!(view.has_subtype(subtype));
        assert!(view.keywords.contains(Keywords::HASTE.union(keyword)));
        assert_eq!(stats(&g, token), body);
        if mode == 2 {
            aim(&mut g, Target::Player(Q));
        }
        settle(&mut g);
        assert_eq!(g.state.players[1].life, if mode == 2 { 19 } else { 20 });
        assert_eq!(g.state.rng, rng);
    }
}

#[test]
fn scions_draw_before_discard_and_have_a_reflexive_target_only_after_four_actual_draws() {
    let mut g = scenario(P);
    let card = summon(&mut g, "The Royal Scions");
    assert_eq!(g.counter_count(card, CounterKind::Loyalty), 5);
    let top = put(&mut g, P, "Island", Zone::Library);
    let bear = field(&mut g, "Bear Cub");
    hand(&mut g, "Mountain");
    let mut loot = g.clone();
    use_ability(&mut loot, card, 0, None);
    pass_pair(&mut loot);
    assert_eq!(loot.object_view(top).zone, Zone::Hand);
    branch(&mut loot, Action::Discard { card: top });
    settle(&mut loot);
    assert_eq!(loot.counter_count(card, CounterKind::Loyalty), 6);
    let mut boost = g.clone();
    use_ability(&mut boost, card, 1, Some(Target::Card(bear)));
    settle(&mut boost);
    assert_eq!(stats(&boost, bear), (4, 2));
    assert!(
        boost
            .keywords(bear)
            .contains(Keywords::FIRST_STRIKE.union(Keywords::TRAMPLE))
    );
    finish_turn(&mut boost);
    assert_eq!(stats(&boost, bear), (2, 2));
    reject(&mut g, activate(card, 2));
    g.add_counter(card, CounterKind::Loyalty, 3);
    let mut no_draw = g.clone();
    field(&mut no_draw, "Eruth, Tormented Prophet");
    use_ability(&mut no_draw, card, 2, None);
    settle(&mut no_draw);
    assert_eq!(no_draw.state.players[0].cards_drawn_this_turn, 0);
    assert_eq!(no_draw.state.players[1].life, 20);
    use_ability(&mut g, card, 2, None);
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    pass_pair(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 4);
    aim(&mut g, Target::Player(Q));
    g.draw_many(P, 1);
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 14);
}

#[test]
fn dance_animates_the_henge_and_its_companion_before_their_shared_entry_is_observed() {
    let mut g = scenario(P);
    let henge = put(&mut g, P, "The Great Henge", Zone::Graveyard);
    let boots = put(&mut g, P, "Swiftfoot Boots", Zone::Graveyard);
    let card = hand(&mut g, "Dance of the Manse");
    act(&mut g, Action::AnnounceCast { card });
    branch(&mut g, Action::ChooseX { value: 9 });
    branch(&mut g, target(boots));
    branch(&mut g, target(henge));
    act(&mut g, Action::FinishTargets);
    payment(&mut g, [1, 1, 0, 0, 1, 8]);
    pass_pair(&mut g);
    for _ in 0..3 {
        if !matches!(g.state.pending, Pending::EntryTimestamp { .. }) {
            break;
        }
        choose(&mut g, |a| matches!(a, Action::ChooseEntryTimestamp { .. }));
    }
    order(&mut g);
    assert_eq!(g.state.stack.len(), 2);
    for id in [henge, boots] {
        assert_eq!(g.object_view(id).kinds, 1 | 16);
        assert_eq!(stats(&g, id), (4, 4));
    }
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 2);
    for id in [henge, boots] {
        assert_eq!(g.counter_count(id, CounterKind::PlusOne), 1);
        assert_eq!(stats(&g, id), (5, 5));
    }
}
