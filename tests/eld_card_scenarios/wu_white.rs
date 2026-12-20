//! Paid white spells and the continuous effects they leave behind.
use crate::common::*;

#[test]
fn acclaimed_contender_rechecks_the_other_knight_and_reveals_only_the_selected_card() {
    let mut g = scenario(P0);
    let contender = put(&mut g, P0, "Acclaimed Contender", Zone::Hand);
    let mut alone = g.clone();
    cast(&mut alone, contender, None);
    settle(&mut alone);
    assert_eq!(stats(&alone, contender), (3, 3));
    let ally = put(&mut g, P0, "Knight of the Keep", Zone::Battlefield);
    let [invalid, knight, aura, equipment, legend] = [
        "Prophetic Prism",
        "Youthful Knight",
        "All That Glitters",
        "Shining Armor",
        "The Circle of Loyalty",
    ]
    .map(|name| put(&mut g, P0, name, Zone::Library));
    cast(&mut g, contender, None);
    pass_pair(&mut g);
    assert_eq!(g.state.stack.len(), 1);
    let mut stale = g.clone();
    stale.move_object(ally, Zone::Hand);
    settle(&mut stale);
    assert_eq!(stale.state.players[0].library.last(), Some(&legend));
    pass_pair(&mut g);
    assert_eq!(g.observe(P0).library_selection.unwrap().remaining.len(), 5);
    assert!(g.observe(P1).library_selection.is_none());
    reject(&mut g, Action::SelectLibrary { card: invalid });
    for pick in [
        Some(knight),
        Some(aura),
        Some(equipment),
        Some(legend),
        None,
    ] {
        let mut child = g.clone();
        if let Some(card) = pick {
            branch(&mut child, Action::SelectLibrary { card });
        }
        branch(&mut child, Action::FinishLibrarySelection);
        let revealed = child.observe(P1).known_hand;
        assert_eq!(revealed.len(), usize::from(pick.is_some()));
        if let Some(id) = pick {
            assert_eq!(revealed, [child.object_ref(id)]);
            assert_eq!(child.object_view(id).zone, Zone::Hand);
        }
        let library = &child.state.players[0].library;
        let count = 5 - usize::from(pick.is_some());
        assert_eq!(library.len(), 8 + count);
        for id in [invalid, knight, aura, equipment, legend] {
            assert_eq!(
                library.iter().take(count).any(|i| *i == id),
                Some(id) != pick
            );
        }
    }
}

#[test]
fn glitters_counts_its_own_controller_and_flutterfox_tracks_artifacts_or_enchantments() {
    let mut g = scenario(P0);
    let fox = put(&mut g, P0, "Flutterfox", Zone::Battlefield);
    let host = put(&mut g, P1, "Bear Cub", Zone::Battlefield);
    put(&mut g, P1, "Short Bow", Zone::Battlefield);
    assert_eq!(stats(&g, fox), (2, 2));
    assert!(!g.keywords(fox).contains(Keywords::FLYING));
    let glitter = put(&mut g, P0, "All That Glitters", Zone::Hand);
    cast(&mut g, glitter, Some(Target::Card(host)));
    settle(&mut g);
    assert_eq!(stats(&g, host), (3, 3));
    assert!(g.keywords(fox).contains(Keywords::FLYING));
    let relic = put(&mut g, P0, "Short Bow", Zone::Battlefield);
    assert_eq!(stats(&g, host), (4, 4));
    g.move_object(glitter, Zone::Graveyard);
    assert_eq!(stats(&g, host), (2, 2));
    assert!(g.keywords(fox).contains(Keywords::FLYING));
    g.move_object(relic, Zone::Exile);
    assert!(!g.keywords(fox).contains(Keywords::FLYING));
}

#[test]
fn absolution_taxes_attacks_even_when_tapped_and_has_protection_from_white() {
    let mut g = scenario(P0);
    let archon = put(&mut g, P1, "Archon of Absolution", Zone::Battlefield);
    assert_eq!(stats(&g, archon), (3, 2));
    assert!(
        g.keywords(archon)
            .contains(Keywords::FLYING.union(Keywords::PROTECTION_WHITE))
    );
    let body = put(&mut g, P0, "Bear Cub", Zone::Battlefield);
    let white = put(&mut g, P0, "Pacifism", Zone::Hand);
    let mut targeting = g.clone();
    act(&mut targeting, Action::AnnounceCast { card: white });
    reject(&mut targeting, target(archon));
    act(&mut targeting, target(body));
    let walker = put(&mut g, P1, "Oko, the Ringleader", Zone::Battlefield);
    g.set_counters(walker, Counters::of(CounterKind::Loyalty, 6));
    g.state.objects[archon as usize].tapped = true;
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for declaration in [
        Action::Attack { card: body },
        Action::AttackPlaneswalker {
            card: body,
            defender: g.object_ref(walker),
        },
    ] {
        let mut paid = g.clone();
        branch(&mut paid, declaration);
        act(&mut paid, Action::FinishAttackers);
        assert_eq!(paid.observe(P0).attack_payment.unwrap().generic, 1);
        reject(&mut paid, Action::PayAttackCost { payment: [0; 6] });
        branch(
            &mut paid,
            Action::PayAttackCost {
                payment: [0, 0, 0, 0, 0, 1],
            },
        );
        assert!(paid.object_view(body).tapped);
    }
}

#[test]
fn ardenvale_paladin_and_rally_count_spent_white_and_rally_counts_the_new_humans() {
    for white in [2, 3] {
        let mut g = scenario(P0);
        let card = put(&mut g, P0, "Ardenvale Paladin", Zone::Hand);
        cast_exact(&mut g, card, None, [white, 0, 0, 0, 0, 4 - white]);
        settle(&mut g);
        assert_eq!(
            g.counter_count(card, CounterKind::PlusOne),
            if white == 3 { 1 } else { 0 }
        );
        assert_eq!(stats(&g, card), if white == 3 { (3, 6) } else { (2, 5) });
        let rally = put(&mut g, P0, "Rally for the Throne", Zone::Hand);
        cast_exact(&mut g, rally, None, [white, 0, 0, 0, 0, 3 - white]);
        settle(&mut g);
        let team = tokens(&g, P0);
        assert_eq!(team.len(), 2);
        for token in team {
            assert_eq!(stats(&g, token.id), (1, 1));
            assert!(token.has_subtype("Human"));
            assert_eq!(token.colors, 1);
        }
        assert_eq!(life(&g), if white == 3 { [23, 20] } else { [20, 20] });
    }
}

#[test]
fn bartered_cow_feeds_its_controller_on_discard_or_death_but_not_mill() {
    let mut g = scenario(P0);
    let cow = put(&mut g, P0, "Bartered Cow", Zone::Hand);
    let mut died = g.clone();
    cast(&mut died, cow, None);
    settle(&mut died);
    assert_eq!(stats(&died, cow), (3, 3));
    died.move_object(cow, Zone::Graveyard);
    let mut milled = g.clone();
    milled.move_object(cow, Zone::Library);
    milled.move_object(cow, Zone::Graveyard);
    g.discard_batch(&[cow], None);
    for (mut child, count) in [(died, 1), (milled, 0), (g, 1)] {
        child.prepare_triggers();
        settle(&mut child);
        let food = tokens(&child, P0);
        assert_eq!(food.len(), count);
        assert!(food.iter().all(|o| o.has_subtype("Food") && o.kinds == 16));
        assert!(tokens(&child, P1).is_empty());
    }
}

#[test]
fn beloved_princess_avoids_large_blockers_and_gains_life_on_damage() {
    let mut g = scenario(P0);
    let princess = put(&mut g, P0, "Beloved Princess", Zone::Battlefield);
    let bear = put(&mut g, P1, "Bear Cub", Zone::Battlefield);
    let giant = put(&mut g, P1, "Hill Giant", Zone::Battlefield);
    assert_eq!(stats(&g, princess), (1, 1));
    attack(&mut g, &[princess]);
    let mut damage = g.clone();
    unblocked(&mut damage);
    assert_eq!(life(&damage), [21, 19]);
    pass_pair(&mut g);
    reject(
        &mut g,
        Action::Block {
            attacker: princess,
            blocker: giant,
        },
    );
    branch(
        &mut g,
        Action::Block {
            attacker: princess,
            blocker: bear,
        },
    );
}

#[test]
fn circle_discounts_for_knights_and_both_its_abilities_create_vigilant_knights() {
    let mut g = scenario(P0);
    let circle = put(&mut g, P0, "The Circle of Loyalty", Zone::Hand);
    let knight = put(&mut g, P0, "Knight of the Keep", Zone::Battlefield);
    put(&mut g, P0, "Youthful Knight", Zone::Battlefield);
    let nonknight = put(&mut g, P0, "Bear Cub", Zone::Battlefield);
    let rival = put(&mut g, P1, "Youthful Knight", Zone::Battlefield);
    branch(&mut g, Action::AnnounceCast { card: circle });
    let price = g.mana_payment_domain().unwrap();
    assert_eq!((price.generic, price.required), (2, [2, 0, 0, 0, 0, 0]));
    act(
        &mut g,
        Action::PayCosts {
            payment: [2, 0, 0, 0, 0, 2],
        },
    );
    settle(&mut g);
    assert_eq!(stats(&g, knight), (4, 3));
    assert_eq!(stats(&g, nonknight), (3, 3));
    assert_eq!(stats(&g, rival), (2, 1));
    let legend = put(&mut g, P0, "Linden, the Steadfast Queen", Zone::Hand);
    cast(&mut g, legend, None);
    assert_eq!(g.state.stack.len(), 2);
    pass_pair(&mut g);
    assert_eq!(tokens(&g, P0).len(), 1);
    assert!(!g.on_battlefield(legend));
    settle(&mut g);
    branch(&mut g, activate(circle, 0));
    branch(
        &mut g,
        Action::PayCosts {
            payment: [1, 0, 0, 0, 0, 3],
        },
    );
    assert!(g.object_view(circle).tapped);
    settle(&mut g);
    let created = tokens(&g, P0);
    assert_eq!(created.len(), 2);
    for token in &created {
        assert_eq!(stats(&g, token.id), (3, 3));
        assert!(token.has_subtype("Knight") && token.keywords.contains(Keywords::VIGILANCE));
        assert_eq!(token.colors, 1);
    }
    g.move_object(circle, Zone::Exile);
    for token in created {
        assert_eq!(stats(&g, token.id), (2, 2));
    }
}

#[test]
fn deafening_silence_counts_earlier_spells_and_adventures_for_each_player() {
    let mut g = scenario(P0);
    let silence = put(&mut g, P0, "Deafening Silence", Zone::Hand);
    let first = put(&mut g, P0, "Ardenvale Tactician", Zone::Hand);
    let other = put(&mut g, P1, "Ardenvale Tactician", Zone::Hand);
    let shock = put(&mut g, P1, "Shock", Zone::Hand);
    cast(&mut g, silence, None);
    settle(&mut g);
    reject(&mut g, Action::AnnounceAdventure { card: first });
    cast(&mut g, first, None);
    settle(&mut g);
    assert!(g.on_battlefield(first));
    act(&mut g, Action::Pass);
    adventure(&mut g, other, Some(Target::Card(first)));
    settle(&mut g);
    assert!(g.object_view(first).tapped);
    act(&mut g, Action::Pass);
    reject(&mut g, Action::AnnounceCast { card: shock });
    g.move_object(silence, Zone::Graveyard);
    branch(&mut g, Action::AnnounceCast { card: shock });
}

#[test]
fn provisions_toughens_only_its_team_and_feeds_it_once() {
    let mut g = scenario(P1);
    let spell = put(&mut g, P1, "Fortifying Provisions", Zone::Hand);
    let own = put(&mut g, P1, "Bear Cub", Zone::Battlefield);
    let other = put(&mut g, P0, "Bear Cub", Zone::Battlefield);
    cast(&mut g, spell, None);
    settle(&mut g);
    let late = put(&mut g, P1, "Knight of the Keep", Zone::Battlefield);
    assert_eq!(
        (stats(&g, own), stats(&g, late), stats(&g, other)),
        ((2, 3), (3, 3), (2, 2))
    );
    let food = tokens(&g, P1);
    assert_eq!(food.len(), 1);
    assert!(food[0].has_subtype("Food"));
    g.move_object(spell, Zone::Hand);
    assert_eq!(stats(&g, own), (2, 2));
}

#[test]
fn happily_ever_after_rechecks_all_three_conditions_on_resolution() {
    let mut g = scenario(P0);
    let source = put(&mut g, P0, "Happily Ever After", Zone::Hand);
    cast(&mut g, source, None);
    settle(&mut g);
    assert_eq!(life(&g), [25, 25]);
    assert_eq!((g.hand_count(P0), g.hand_count(P1)), (1, 1));
    g.state.players[0].life = 20;
    let colors = put(&mut g, P0, "Jodah, the Unifier", Zone::Battlefield);
    put(&mut g, P0, "Bear Cub", Zone::Battlefield);
    put(&mut g, P0, "Island", Zone::Battlefield);
    put(&mut g, P0, "Short Bow", Zone::Battlefield);
    put(&mut g, P0, "Shock", Zone::Graveyard);
    let sixth = put(&mut g, P0, "Divination", Zone::Graveyard);
    let upkeep = |g: &mut Game| {
        g.begin_step(Step::Upkeep);
        g.prepare_triggers();
    };
    let mut other = g.clone();
    other.state.active = P1;
    upkeep(&mut other);
    assert!(other.state.stack.is_empty());
    for missing in [Some(colors), Some(sixth), None] {
        let remove = |game: &mut Game| {
            if let Some(id) = missing {
                game.move_object(id, Zone::Exile);
            } else {
                game.state.players[0].life = 19;
            }
        };
        let mut before = g.clone();
        remove(&mut before);
        upkeep(&mut before);
        assert!(before.state.stack.is_empty());
        let mut later = g.clone();
        upkeep(&mut later);
        assert_eq!(later.state.stack.len(), 1);
        remove(&mut later);
        settle(&mut later);
        assert_eq!(later.outcome(), None);
    }
    upkeep(&mut g);
    settle(&mut g);
    assert_eq!(g.outcome(), Some(Outcome::Winner(P0)));
}

#[test]
fn harmonious_archon_sets_both_teams_except_archons_before_bonuses() {
    let mut g = scenario(P0);
    let source = put(&mut g, P0, "Harmonious Archon", Zone::Hand);
    let other = put(&mut g, P1, "Archon of Absolution", Zone::Battlefield);
    let griffin = put(&mut g, P1, "Prized Griffin", Zone::Battlefield);
    let bear = put(&mut g, P0, "Bear Cub", Zone::Battlefield);
    g.add_counter(bear, CounterKind::PlusOne, 1);
    assert_eq!(stats(&g, griffin), (3, 4));
    assert!(g.keywords(griffin).contains(Keywords::FLYING));
    cast(&mut g, source, None);
    settle(&mut g);
    assert_eq!(stats(&g, source), (4, 5));
    assert!(g.keywords(source).contains(Keywords::FLYING));
    assert_eq!(stats(&g, other), (3, 2));
    assert_eq!(stats(&g, griffin), (3, 3));
    assert_eq!(stats(&g, bear), (4, 4));
    let team = tokens(&g, P0);
    assert_eq!(team.len(), 2);
    for human in &team {
        assert!(human.has_subtype("Human"));
        assert_eq!(stats(&g, human.id), (3, 3));
    }
    g.move_object(source, Zone::Graveyard);
    for human in team {
        assert_eq!(stats(&g, human.id), (1, 1));
    }
    assert_eq!(stats(&g, griffin), (3, 4));
}

#[test]
fn hushbringer_stops_both_players_creature_entries_and_deaths_until_silenced() {
    let mut g = scenario(P0);
    let source = put(&mut g, P0, "Hushbringer", Zone::Hand);
    cast(&mut g, source, None);
    settle(&mut g);
    assert_eq!(stats(&g, source), (1, 2));
    assert!(
        g.keywords(source)
            .contains(Keywords::FLYING.union(Keywords::LIFELINK))
    );
    for seat in [P0, P1] {
        let cow = put(&mut g, seat, "Bartered Cow", Zone::Battlefield);
        let wall = put(&mut g, seat, "Wall of Runes", Zone::Hand);
        g.move_object(cow, Zone::Graveyard);
        g.move_object(wall, Zone::Battlefield);
        g.prepare_triggers();
        assert!(g.state.stack.is_empty());
        assert!(g.state.ordering_triggers.is_empty());
    }
    let pacify = put(&mut g, P0, "Witness Protection", Zone::Hand);
    cast(&mut g, pacify, Some(Target::Card(source)));
    settle(&mut g);
    let cow = put(&mut g, P1, "Bartered Cow", Zone::Battlefield);
    g.move_object(cow, Zone::Graveyard);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(tokens(&g, P1).len(), 1);
}

#[test]
fn worthy_knight_rewards_knight_spells_and_venerable_knight_rewards_only_a_friendly_knight() {
    let mut g = scenario(P0);
    let worthy = put(&mut g, P0, "Worthy Knight", Zone::Battlefield);
    let old = put(&mut g, P0, "Venerable Knight", Zone::Hand);
    let young = put(&mut g, P0, "Youthful Knight", Zone::Hand);
    let plain = put(&mut g, P0, "Knight of the Keep", Zone::Hand);
    let enemy = put(&mut g, P1, "Knight of the Keep", Zone::Battlefield);
    let tactician = put(&mut g, P0, "Ardenvale Tactician", Zone::Hand);
    adventure(&mut g, tactician, Some(Target::Card(enemy)));
    settle(&mut g);
    assert!(tokens(&g, P0).is_empty());
    for (index, id) in [old, young, plain].into_iter().enumerate() {
        cast(&mut g, id, None);
        assert_eq!(g.state.stack.len(), 2);
        settle(&mut g);
        assert_eq!(tokens(&g, P0).len(), index + 1);
    }
    assert_eq!(stats(&g, worthy), (2, 2));
    assert_eq!(stats(&g, old), (2, 1));
    assert_eq!(stats(&g, plain), (3, 2));
    assert!(!g.object_view(plain).card.has_rules_abilities());
    assert_eq!(stats(&g, young), (2, 1));
    assert!(g.keywords(young).contains(Keywords::FIRST_STRIKE));
    let human = &tokens(&g, P0)[0];
    assert!(human.has_subtype("Human"));
    assert_eq!((human.colors, stats(&g, human.id)), (1, (1, 1)));
    g.move_object(old, Zone::Graveyard);
    g.prepare_triggers();
    reject(&mut g, target(human.id));
    reject(&mut g, target(enemy));
    aim(&mut g, Target::Card(young));
    settle(&mut g);
    assert_eq!(g.counter_count(young, CounterKind::PlusOne), 1);
    assert_eq!(stats(&g, young), (3, 2));
}

#[test]
fn pathlighter_adds_counters_to_controlled_adventurers_with_and_without_adventuring() {
    let mut g = scenario(P0);
    let light = put(&mut g, P0, "Mysterious Pathlighter", Zone::Battlefield);
    assert_eq!(stats(&g, light), (2, 2));
    assert!(g.keywords(light).contains(Keywords::FLYING));
    let direct = put(&mut g, P0, "Faerie Guidemother", Zone::Hand);
    let journey = put(&mut g, P0, "Merfolk Secretkeeper", Zone::Hand);
    let other = put(&mut g, P1, "Faerie Guidemother", Zone::Hand);
    let ordinary = put(&mut g, P0, "Bear Cub", Zone::Hand);
    for id in [direct, ordinary] {
        cast(&mut g, id, None);
        settle(&mut g);
    }
    adventure(&mut g, journey, Some(Target::Player(P1)));
    settle(&mut g);
    recast(&mut g, journey);
    g.stage_entries(vec![g.entry_move(other, Zone::Battlefield, false)], None);
    assert_eq!(
        [direct, journey, ordinary, other].map(|id| g.counter_count(id, CounterKind::PlusOne)),
        [1, 1, 0, 0]
    );
}

#[test]
fn outflank_counts_on_resolution_and_righteousness_requires_a_blocker() {
    let mut g = scenario(P0);
    let attacker = put(&mut g, P0, "Bear Cub", Zone::Battlefield);
    let idle = put(&mut g, P0, "Bear Cub", Zone::Battlefield);
    let wall = put(&mut g, P1, "Wall of Runes", Zone::Battlefield);
    let pump = put(&mut g, P0, "Righteousness", Zone::Hand);
    let spell = put(&mut g, P0, "Outflank", Zone::Hand);
    attack(&mut g, &[attacker]);
    reject(&mut g, Action::AnnounceCast { card: pump });
    pass_pair(&mut g);
    act(
        &mut g,
        Action::Block {
            attacker,
            blocker: wall,
        },
    );
    act(&mut g, Action::FinishBlockers);
    g.state.players[0].mana = [2, 0, 0, 0, 0, 0];
    branch(&mut g, Action::AnnounceCast { card: pump });
    reject(&mut g, target(attacker));
    aim(&mut g, Target::Card(wall));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, wall), (7, 11));
    branch(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, target(idle));
    assert!(g.legal_actions().contains(&target(attacker)));
    aim(&mut g, Target::Card(wall));
    pay(&mut g);
    g.move_object(idle, Zone::Hand);
    settle(&mut g);
    assert_eq!(g.object_view(wall).damage, 1);
    g.state.step = Step::End;
    pass_pair(&mut g);
    assert_eq!(stats(&g, wall), (0, 4));
}

#[test]
fn shining_armor_flashes_onto_a_knight_then_equips_a_nonknight() {
    let mut g = scenario(P0);
    let gear = put(&mut g, P0, "Shining Armor", Zone::Hand);
    let own = put(&mut g, P0, "Youthful Knight", Zone::Battlefield);
    let enemy = put(&mut g, P1, "Knight of the Keep", Zone::Battlefield);
    let bear = put(&mut g, P0, "Bear Cub", Zone::Battlefield);
    let other = put(&mut g, P0, "Bear Cub", Zone::Hand);
    cast(&mut g, other, None);
    cast(&mut g, gear, None);
    pass_pair(&mut g);
    reject(&mut g, target(enemy));
    reject(&mut g, target(bear));
    aim(&mut g, Target::Card(own));
    pass_pair(&mut g);
    assert_eq!(stats(&g, own), (2, 3));
    assert!(g.keywords(own).contains(Keywords::VIGILANCE));
    reject(&mut g, activate(gear, 0));
    settle(&mut g);
    branch(&mut g, activate(gear, 0));
    aim(&mut g, Target::Card(bear));
    assert_eq!(g.mana_payment_domain().unwrap().generic, 3);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, bear), (2, 4));
    assert!(g.keywords(bear).contains(Keywords::VIGILANCE));
    assert_eq!(stats(&g, own), (2, 1));
    assert!(!g.keywords(own).contains(Keywords::VIGILANCE));
}

#[test]
fn silverflame_counters_last_but_adamant_vigilance_expires() {
    for white in [2, 3] {
        let mut g = scenario(P0);
        let ritual = put(&mut g, P0, "Silverflame Ritual", Zone::Hand);
        let own = [0, 1].map(|_| put(&mut g, P0, "Bear Cub", Zone::Battlefield));
        let rival = put(&mut g, P1, "Bear Cub", Zone::Battlefield);
        cast_exact(&mut g, ritual, None, [white, 0, 0, 0, 0, 4 - white]);
        settle(&mut g);
        let late = put(&mut g, P0, "Bear Cub", Zone::Battlefield);
        for id in own {
            assert_eq!(g.counter_count(id, CounterKind::PlusOne), 1);
            assert_eq!(g.keywords(id).contains(Keywords::VIGILANCE), white == 3);
        }
        for id in [rival, late] {
            assert_eq!(stats(&g, id), (2, 2));
            assert!(!g.keywords(id).contains(Keywords::VIGILANCE));
        }
        g.state.step = Step::End;
        pass_pair(&mut g);
        for id in own {
            assert_eq!(stats(&g, id), (3, 3));
            assert!(!g.keywords(id).contains(Keywords::VIGILANCE));
        }
    }
}

#[test]
fn tower_locks_mana_and_combat_until_flying_or_true_loves_kiss_removes_it() {
    let mut g = scenario(P0);
    let tower = put(&mut g, P0, "Trapped in the Tower", Zone::Hand);
    let kiss = put(&mut g, P0, "True Love's Kiss", Zone::Hand);
    let flying = put(&mut g, P1, "Prized Griffin", Zone::Battlefield);
    let elf = put(&mut g, P0, "Llanowar Elves", Zone::Battlefield);
    let artifact = put(&mut g, P1, "Short Bow", Zone::Battlefield);
    let mana = |game: &Game| {
        game.legal_actions()
            .iter()
            .any(|a| matches!(a,Action::TapMana{card}|Action::ActivateMana{card,..} if *card==elf))
    };
    assert!(mana(&g));
    branch(&mut g, Action::AnnounceCast { card: tower });
    reject(&mut g, target(flying));
    aim(&mut g, Target::Card(elf));
    pay(&mut g);
    settle(&mut g);
    assert!(!mana(&g));
    assert!(g.combat_restricted(elf, true) && g.combat_restricted(elf, false));
    let mut airborne = g.clone();
    airborne.grant_keyword_effects(&[elf], airborne.object_ref(elf), Keywords::FLYING);
    airborne.state_based_actions();
    assert_eq!(airborne.object_view(tower).zone, Zone::Graveyard);
    assert!(mana(&airborne));
    branch(&mut g, Action::AnnounceCast { card: kiss });
    reject(&mut g, target(elf));
    assert!(g.legal_actions().contains(&target(artifact)));
    aim(&mut g, Target::Card(tower));
    pay(&mut g);
    let mut stale = g.clone();
    stale.move_object(tower, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.hand_count(P0), 0);
    settle(&mut g);
    assert_eq!(g.object_view(tower).zone, Zone::Exile);
    assert_eq!(g.hand_count(P0), 1);
    assert!(mana(&g));
}
