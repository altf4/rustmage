//! White spells and the matching blue death trigger for land animation.
use crate::ogw_wu_support::*;

const WALKER: &str = "Jace, Wielder of Mysteries";

#[test]
fn call_searches_for_a_planeswalker_and_shuffles_even_after_failing_to_find() {
    let mut root = scenario(Q);
    let walker = put(&mut root, Q, WALKER, Zone::Library);
    let other = put(&mut root, Q, "Hill Giant", Zone::Library);
    cast_from_hand(&mut root, "Call the Gatewatch", None);
    passes(&mut root);
    reject(&mut root, Action::ChooseSearch { card: other });
    assert!(root.observe(P).search_choice.is_none());
    for find in [false, true] {
        let mut g = root.clone();
        let mut expected = g.state.players[1].library.to_vec();
        let mut rng = g.state.rng;
        if find {
            expected.retain(|&id| id != walker);
            act(&mut g, Action::ChooseSearch { card: walker });
        }
        rng.shuffle(&mut expected);
        branch(&mut g, Action::FinishSearch);
        settle(&mut g);
        assert_eq!(&g.state.players[1].library[..], expected);
        assert_eq!(g.state.rng, rng);
        assert_eq!(
            g.object_view(walker).zone,
            if find { Zone::Hand } else { Zone::Library }
        );
        assert_eq!(
            g.observe(P).known_hand.contains(&g.object_ref(walker)),
            find
        );
    }
}

#[test]
fn reflection_uses_current_power_and_prevents_the_whole_next_hit_only_once() {
    let mut g = scenario(P);
    let source = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let victim = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    cast_from_hand(&mut g, "Dazzling Reflection", Some(Target::Card(source)));
    cast_from_hand(&mut g, "Giant Growth", Some(Target::Card(source)));
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 25);
    let events = [Target::Player(P), Target::Card(victim)].map(|target| DamageEvent {
        source: g.damage_source(source),
        target,
        amount: 2,
        combat: false,
        preventable: true,
    });
    for n in [0, 2] {
        g.apply_damage_batch(&events);
        g.advance_replacements(true);
        assert_eq!(g.state.players[0].life, 25 - n);
        assert_eq!(g.object_view(victim).damage, n);
    }
}

#[test]
fn glare_destroys_a_large_attacker_but_rechecks_combat_on_resolution() {
    let mut g = scenario(P);
    let giant = put(&mut g, P, "Colossal Dreadmaw", Zone::Battlefield);
    let idle = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let card = named(&mut g, P, "Immolating Glare", Zone::Hand);
    reject(&mut g, Action::AnnounceCast { card });
    attack(&mut g, &[giant]);
    g.state.players[0].mana = [1, 0, 0, 0, 0, 1];
    act(&mut g, Action::AnnounceCast { card });
    reject(&mut g, target(idle));
    act(&mut g, target(giant));
    pay(&mut g);
    let mut safe = g.clone();
    safe.remove_from_combat(giant, safe.object_ref(giant));
    settle(&mut safe);
    assert!(safe.on_battlefield(giant));
    settle(&mut g);
    assert_eq!(g.object_view(giant).zone, Zone::Graveyard);
}

#[test]
fn blessings_stack_stats_vigilance_and_additional_blocks_on_an_opposing_creature() {
    let mut g = scenario(P);
    let blocker = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let attackers = [(); 4].map(|()| put(&mut g, P, "Hill Giant", Zone::Battlefield));
    let mut auras = Vec::new();
    for _ in 0..2 {
        auras.push(cast_from_hand(
            &mut g,
            "Iona's Blessing",
            Some(Target::Card(blocker)),
        ));
        settle(&mut g);
    }
    for remaining in (0..=2).rev() {
        let size = 2 + 2 * remaining as i128;
        assert_eq!(stats(&g, blocker), (size, size));
        assert_eq!(
            g.keywords(blocker).contains(Keywords::VIGILANCE),
            remaining > 0
        );
        let mut child = g.clone();
        attack(&mut child, &attackers);
        passes(&mut child);
        let block = |attacker| Action::Block { attacker, blocker };
        for &id in &attackers[..=remaining] {
            act(&mut child, block(id));
        }
        reject(&mut child, block(attackers[remaining + 1]));
        if let Some(aura) = auras.pop() {
            g.move_object(aura, Zone::Graveyard);
        }
    }
}

#[test]
fn linvala_checks_both_deficits_including_herself_on_entry_and_again_on_resolution() {
    let mut g = scenario(P);
    put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let spell = named(&mut g, P, "Linvala, the Preserver", Zone::Hand);
    let mut tied = g.clone();
    cast(&mut tied, spell, None);
    passes(&mut tied);
    assert!(tied.state.stack.is_empty());
    assert_eq!(stats(&tied, spell), (5, 5));
    assert!(tied.keywords(spell).contains(Keywords::FLYING));
    g.state.players[0].life = 17;
    let second = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    cast(&mut g, spell, None);
    passes(&mut g);
    order_triggers(&mut g);
    assert_eq!(g.state.stack.len(), 2);
    for (equal_life, equal_creatures) in [(false, false), (false, true), (true, false)] {
        let mut child = g.clone();
        if equal_life {
            child.state.players[0].life = 20;
        }
        if equal_creatures {
            child.move_object(second, Zone::Hand);
        }
        settle(&mut child);
        assert_eq!(
            child.state.players[0].life,
            if equal_life { 20 } else { 22 }
        );
        let angels: Vec<_> = child.controlled_token_ids(P).collect();
        assert_eq!(angels.len(), usize::from(!equal_creatures));
        if !equal_creatures {
            let angel = child.object_view(angels[0]);
            assert!(angel.has_subtype("Angel") && angel.keywords.contains(Keywords::FLYING));
            assert_eq!(
                (angel.power, angel.toughness, angel.colors),
                (3, 3, colors::WHITE)
            );
        }
    }
}

#[test]
fn gideon_creates_kor_allies_and_adds_only_to_friendly_entry_loyalty() {
    let mut g = scenario(P);
    cast_from_hand(&mut g, "Oath of Gideon", None);
    settle(&mut g);
    let tokens: Vec<_> = g.controlled_token_ids(P).collect();
    assert_eq!(tokens.len(), 2);
    for id in tokens {
        let token = g.object_view(id);
        assert!(token.has_subtype("Kor") && token.has_subtype("Ally"));
        assert_eq!(
            (token.power, token.toughness, token.colors),
            (1, 1, colors::WHITE)
        );
        assert!(!token.card.has_rules_abilities());
    }
    let ours = cast_from_hand(&mut g, WALKER, None);
    settle(&mut g);
    assert_eq!(g.counter_count(ours, CounterKind::Loyalty), 5);
    act(&mut g, activate(ours));
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.counter_count(ours, CounterKind::Loyalty), 6);
    g.state.active = Q;
    g.give_priority();
    let theirs = cast_from_hand(&mut g, WALKER, None);
    settle(&mut g);
    assert_eq!(g.counter_count(theirs, CounterKind::Loyalty), 4);
}

#[test]
fn wall_enters_or_sire_dies_to_offer_permanent_hasty_animation_of_a_controlled_land() {
    for (name, death, keyword, size) in [
        ("Wall of Resurgence", false, Keywords::DEFENDER, (0, 6)),
        ("Cyclone Sire", true, Keywords::FLYING, (3, 4)),
    ] {
        let mut g = scenario(P);
        let forest = put(&mut g, P, "Forest", Zone::Battlefield);
        let enemy = put(&mut g, Q, "Forest", Zone::Battlefield);
        let source = cast_from_hand(&mut g, name, None);
        passes(&mut g);
        assert!(g.keywords(source).contains(keyword));
        assert_eq!(stats(&g, source), size);
        if death {
            assert!(g.state.stack.is_empty());
            let mut exile = g.clone();
            exile.move_object(source, Zone::Exile);
            exile.prepare_triggers();
            assert_eq!(exile.state.pending, Pending::Priority);
            assert!(exile.state.stack.is_empty());
            cast_from_hand(&mut g, "Murder", Some(Target::Card(source)));
            passes(&mut g);
            assert_eq!(g.object_view(source).zone, Zone::Graveyard);
        }
        reject(&mut g, target(enemy));
        act(&mut g, target(forest));
        finish_targets(&mut g);
        let mut prohibited = g.clone();
        put(&mut prohibited, Q, "Solemnity", Zone::Battlefield);
        settle(&mut prohibited);
        assert!(!prohibited.is_creature(forest));
        let mut lost = g.clone();
        lost.record_control(lost.object_ref(forest), Q, None);
        settle(&mut lost);
        assert!(!lost.is_creature(forest));
        passes(&mut g);
        let mut decline = g.clone();
        act(&mut decline, Action::ChooseOptional { accept: false });
        assert!(!decline.is_creature(forest));
        assert_eq!(decline.counter_count(forest, CounterKind::PlusOne), 0);
        branch(&mut g, Action::ChooseOptional { accept: true });
        settle(&mut g);
        assert_eq!(g.counter_count(forest, CounterKind::PlusOne), 3);
        assert_eq!(stats(&g, forest), (3, 3));
        assert!(g.keywords(forest).contains(Keywords::HASTE));
        if !death {
            g.move_object(source, Zone::Graveyard);
        }
        let before = g.state.players[0].mana[4];
        act(&mut g, Action::TapMana { card: forest });
        assert_eq!(g.state.players[0].mana[4], before + 1);
        g.finish_cleanup();
        let land = g.object_view(forest);
        assert_eq!(
            land.kinds & (CREATURE_KIND | LAND_KIND),
            CREATURE_KIND | LAND_KIND
        );
        assert!(land.has_subtype("Elemental") && land.has_subtype("Forest"));
        assert!(land.keywords.contains(Keywords::HASTE));
        assert_eq!(stats(&g, forest), (3, 3));
    }
}
