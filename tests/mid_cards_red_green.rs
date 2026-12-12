use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn enter(g: &mut Game, name: &str) -> CardId {
    let p = g.state.active;
    let id = put(g, p, name, Zone::Hand);
    cast(g, id, None);
    settle(g);
    id
}
fn change(g: &mut Game, time: DayNight) {
    g.become_day_night(time);
    g.prepare_triggers();
    settle(g);
}
fn finish_targets(g: &mut Game) {
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
}
fn tap_damage(card: CardId) -> Action {
    Action::Activate {
        card,
        ability: 0,
        target: None,
        payment: [0; 6],
        counter_payment: Counters::default(),
    }
}

#[test]
fn bound_creatures_transform_in_place_with_their_printed_stats_and_reach() {
    let p = Player::P0;
    for (front, back, first, second, reach) in [
        ("Tavern Ruffian", "Tavern Smasher", (2, 5), (6, 5), false),
        ("Bird Admirer", "Wing Shredder", (1, 4), (3, 5), true),
        (
            "Burly Breaker",
            "Dire-Strain Demolisher",
            (6, 5),
            (8, 7),
            false,
        ),
    ] {
        let mut g = scenario(p);
        let id = enter(&mut g, front);
        let exact = g.object_ref(id);
        assert_eq!(g.observe(p).day_night, Some(DayNight::Day));
        assert_eq!(stats(&g, id), first);
        assert_eq!(g.keywords(id).contains(Keywords::REACH), reach);
        change(&mut g, DayNight::Night);
        assert_eq!(g.object_ref(id), exact);
        assert_eq!(g.object_view(id).name, back);
        assert_eq!(stats(&g, id), second);
        assert_eq!(g.keywords(id).contains(Keywords::REACH), reach);
        let new = enter(&mut g, front);
        assert_eq!(g.object_view(new).name, back);
        change(&mut g, DayNight::Day);
        assert_eq!(stats(&g, id), first);
    }
}

#[test]
fn painter_and_howler_pump_on_the_casters_spells_and_the_alchemist_untaps() {
    let p = Player::P0;
    for (night, expected) in [(false, (3, 4)), (true, (5, 6))] {
        let mut g = scenario(p);
        let painter = enter(&mut g, "Spellrune Painter");
        if night {
            change(&mut g, DayNight::Night);
        }
        let alchemist = put(&mut g, p, "Thermo-Alchemist", Zone::Battlefield);
        assert!(g.keywords(alchemist).contains(Keywords::DEFENDER));
        act(&mut g, tap_damage(alchemist));
        settle(&mut g);
        assert!(g.object_view(alchemist).tapped);
        assert_eq!(g.state.players[p.other().index()].life, 19);
        enter(&mut g, "Bear Cub");
        assert!(g.object_view(alchemist).tapped);
        let shock = put(&mut g, p.other(), "Shock", Zone::Hand);
        act(&mut g, Action::Pass);
        cast(&mut g, shock, Some(Target::Player(p)));
        settle(&mut g);
        assert!(g.object_view(alchemist).tapped);
        let sorcery = put(&mut g, p, "Divination", Zone::Hand);
        cast(&mut g, sorcery, None);
        while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
            choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
        }
        settle(&mut g);
        assert!(!g.object_view(alchemist).tapped);
        assert_eq!(stats(&g, painter), expected);
        act(&mut g, tap_damage(alchemist));
        settle(&mut g);
        assert_eq!(g.state.players[p.other().index()].life, 18);
        g.finish_cleanup();
        assert_eq!(g.observe(p).day_night, Some(DayNight::Day));
        assert_eq!(stats(&g, painter), (2, 3));
    }
}

#[test]
fn village_watch_has_haste_and_the_reavers_grant_it_to_their_wolves_and_werewolves() {
    let p = Player::P1;
    let mut g = scenario(p);
    let wolf = put(&mut g, p, "Snarling Wolf", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Snarling Wolf", Zone::Battlefield);
    let unrelated = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let source = enter(&mut g, "Village Watch");
    assert!(g.keywords(source).contains(Keywords::HASTE));
    assert!(!g.keywords(wolf).contains(Keywords::HASTE));
    let werewolf = enter(&mut g, "Tavern Ruffian");
    change(&mut g, DayNight::Night);
    assert_eq!(g.object_view(source).name, "Village Reavers");
    for id in [wolf, werewolf, source] {
        assert!(g.keywords(id).contains(Keywords::HASTE));
    }
    for id in [unrelated, enemy] {
        assert!(!g.keywords(id).contains(Keywords::HASTE));
    }
    g.move_object(source, Zone::Graveyard);
    assert!(!g.keywords(wolf).contains(Keywords::HASTE));
}

#[test]
fn ward_costs_one_by_day_and_three_by_night() {
    let p = Player::P0;
    for (time, fee) in [(DayNight::Day, 1), (DayNight::Night, 3)] {
        let mut g = scenario(p);
        let creature = enter(&mut g, "Burly Breaker");
        change(&mut g, time);
        let shock = put(&mut g, p.other(), "Shock", Zone::Hand);
        act(&mut g, Action::Pass);
        cast(&mut g, shock, Some(Target::Card(creature)));
        pair(&mut g);
        let mut decline = g.clone();
        act(&mut decline, Action::DeclineResolutionMana);
        settle(&mut decline);
        assert_eq!(decline.object_view(creature).damage, 0);
        let mut wrong = [0; 6];
        wrong[5] = fee - 1;
        reject(&mut g, Action::PayResolutionMana { payment: wrong });
        let mut payment = [0; 6];
        payment[5] = fee;
        act(&mut g, Action::PayResolutionMana { payment });
        settle(&mut g);
        assert_eq!(g.object_view(creature).damage, 2);
    }
}

#[test]
fn stolen_vitality_grants_trample_on_your_turn_and_first_strike_on_the_opponents() {
    let p = Player::P1;
    for active in [p, p.other()] {
        let mut g = scenario(active);
        let id = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        let spell = put(&mut g, p, "Stolen Vitality", Zone::Hand);
        if active != p {
            act(&mut g, Action::Pass);
        }
        cast(&mut g, spell, Some(Target::Card(id)));
        settle(&mut g);
        assert_eq!(stats(&g, id), (5, 3));
        assert_eq!(g.keywords(id).contains(Keywords::TRAMPLE), active == p);
        assert_eq!(g.keywords(id).contains(Keywords::FIRST_STRIKE), active != p);
        g.finish_cleanup();
        assert_eq!(stats(&g, id), (2, 2));
        assert_eq!(g.keywords(id), Keywords::NONE);
    }
}

#[test]
fn sunstreak_establishes_day_and_can_return_tapped_only_on_a_later_transition() {
    let p = Player::P1;
    let mut g = scenario(p);
    let grave = put(&mut g, p, "Sunstreak Phoenix", Zone::Graveyard);
    let first = enter(&mut g, "Sunstreak Phoenix");
    assert_eq!(g.observe(p).day_night, Some(DayNight::Day));
    assert!(g.keywords(first).contains(Keywords::FLYING));
    assert_eq!(g.object_view(grave).zone, Zone::Graveyard);
    g.become_day_night(DayNight::Night);
    g.prepare_triggers();
    assert_eq!(g.state.stack.len(), 1);
    let mut stale = g.clone();
    stale.move_object(grave, Zone::Hand);
    stale.move_object(grave, Zone::Graveyard);
    pair(&mut stale);
    if stale
        .legal_actions()
        .iter()
        .any(|a| matches!(a, Action::PayResolutionMana { .. }))
    {
        choose(&mut stale, |a| {
            matches!(a, Action::PayResolutionMana { .. })
        });
    }
    settle(&mut stale);
    assert_eq!(stale.object_view(grave).zone, Zone::Graveyard);
    pair(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    assert_eq!(decline.object_view(grave).zone, Zone::Graveyard);
    act(
        &mut g,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 1, 0, 1],
        },
    );
    settle(&mut g);
    assert!(g.on_battlefield(grave) && g.object_view(grave).tapped);
    assert_eq!(g.observe(p).day_night, Some(DayNight::Night));
}

#[test]
fn ambusher_requires_prior_life_loss_then_counts_your_current_vampires_on_resolution() {
    let p = Player::P0;
    let mut g = scenario(p);
    let first = enter(&mut g, "Voldaren Ambusher");
    let victim = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    assert_eq!(g.object_view(victim).damage, 0);
    g.lose_life(p.other(), 1);
    let source = put(&mut g, p, "Voldaren Ambusher", Zone::Hand);
    cast(&mut g, source, None);
    pair(&mut g);
    let mut skipped = g.clone();
    act(&mut skipped, Action::FinishTargets);
    settle(&mut skipped);
    assert_eq!(skipped.object_view(victim).damage, 0);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(victim),
        },
    );
    finish_targets(&mut g);
    put(&mut g, p.other(), "Voldaren Stinger", Zone::Battlefield);
    g.move_object(first, Zone::Hand);
    settle(&mut g);
    assert_eq!(g.object_view(victim).damage, 1);
}

#[test]
fn stinger_attacks_with_first_strike_and_its_paid_power_boosts_stack() {
    let p = Player::P1;
    let mut g = scenario(p);
    let stinger = put(&mut g, p, "Voldaren Stinger", Zone::Battlefield);
    assert!(!g.keywords(stinger).contains(Keywords::FIRST_STRIKE));
    g.state.players[p.index()].mana = [0, 0, 0, 2, 0, 4];
    for _ in 0..2 {
        act(
            &mut g,
            Action::Activate {
                card: stinger,
                ability: 0,
                target: None,
                payment: [0, 0, 0, 1, 0, 2],
                counter_payment: Counters::default(),
            },
        );
        settle(&mut g);
    }
    assert_eq!(stats(&g, stinger), (5, 1));
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: stinger });
    act(&mut g, Action::FinishAttackers);
    assert!(g.keywords(stinger).contains(Keywords::FIRST_STRIKE));
}

#[test]
fn augur_keeps_the_top_private_with_land_and_coven_creature_permissions() {
    let p = Player::P1;
    let mut g = scenario(p);
    let augur = put(&mut g, p, "Augur of Autumn", Zone::Battlefield);
    let bear = put(&mut g, p, "Bear Cub", Zone::Library);
    let land = put(&mut g, p, "Forest", Zone::Library);
    assert_eq!(g.visible_library_top(p, p), Some(g.object_ref(land)));
    assert_eq!(g.visible_library_top(p.other(), p), None);
    act(&mut g, Action::PlayLand { card: land });
    put(&mut g, p, "Hill Giant", Zone::Battlefield);
    reject(&mut g, Action::AnnounceCast { card: bear });
    let elf = put(&mut g, p, "Llanowar Elves", Zone::Battlefield);
    let snapshot = g.snapshot();
    let mut loss = g.clone();
    loss.move_object(elf, Zone::Hand);
    reject(&mut loss, Action::AnnounceCast { card: bear });
    loss.move_object(augur, Zone::Hand);
    assert_eq!(loss.visible_library_top(p, p), None);
    let index = g
        .legal_actions()
        .iter()
        .position(|a| *a == Action::AnnounceCast { card: bear })
        .unwrap();
    g.apply_index(p, g.revision(), index).unwrap();
    pay(&mut g);
    assert_eq!(
        g.state.stack.last().unwrap().cast.unwrap().origin,
        Zone::Library
    );
    settle(&mut g);
    assert!(g.on_battlefield(bear));
    g.restore(&snapshot).unwrap();
    let instant = put(&mut g, p, "Shock", Zone::Library);
    reject(&mut g, Action::AnnounceCast { card: instant });
}

#[test]
fn bounding_wolf_can_enter_on_the_opponents_turn_and_block_a_flier() {
    let p = Player::P1;
    let mut g = scenario(p.other());
    let flier = put(&mut g, p.other(), "Healer's Hawk", Zone::Battlefield);
    let wolf = put(&mut g, p, "Bounding Wolf", Zone::Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, wolf, None);
    settle(&mut g);
    assert_eq!(stats(&g, wolf), (3, 2));
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: flier });
    act(&mut g, Action::FinishAttackers);
    for _ in 0..6 {
        if matches!(g.state.pending, Pending::Blockers) {
            break;
        }
        act(&mut g, Action::Pass);
    }
    act(
        &mut g,
        Action::Block {
            blocker: wolf,
            attacker: flier,
        },
    );
}

#[test]
fn bramble_armor_attaches_on_entry_and_equips_a_second_creature_at_sorcery_speed() {
    let p = Player::P0;
    let mut g = scenario(p);
    let first = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let second = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let foreign = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let gear = put(&mut g, p, "Bramble Armor", Zone::Hand);
    cast(&mut g, gear, None);
    pair(&mut g);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(foreign),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(first),
        },
    );
    settle(&mut g);
    assert_eq!(stats(&g, first), (4, 3));
    let activation = Action::AnnounceActivate {
        card: gear,
        ability: 0,
        counter_payment: Counters::default(),
    };
    g.state.step = Step::Upkeep;
    reject(&mut g, activation.clone());
    g.state.step = Step::Main1;
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 3];
    reject(&mut g, activation.clone());
    g.state.players[p.index()].mana[5] = 4;
    act(&mut g, activation);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(second),
        },
    );
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, first), (2, 2));
    assert_eq!(stats(&g, second), (5, 4));
}

#[test]
fn tracker_investigates_and_needs_a_controlled_token_and_weaver_dies_into_a_reach_spider() {
    let p = Player::P0;
    let mut g = scenario(p);
    let tracker = enter(&mut g, "Briarbridge Tracker");
    assert!(g.keywords(tracker).contains(Keywords::VIGILANCE));
    let tokens = |g: &Game, sub: &str| {
        g.observe(p)
            .objects
            .into_iter()
            .filter(|o| {
                o.is_token()
                    && o.zone == Zone::Battlefield
                    && o.has_subtype(sub)
                    && o.controller == p
            })
            .map(|o| o.id)
            .collect::<Vec<_>>()
    };
    let clues = tokens(&g, "Clue");
    assert_eq!(clues.len(), 1);
    assert_eq!(stats(&g, tracker), (4, 3));
    g.create_token_batch_capture(
        p.other(),
        Card::from_name("@token/hob-wolf").unwrap(),
        1,
        false,
        None,
        true,
    );
    g.move_object(clues[0], Zone::Graveyard);
    assert_eq!(stats(&g, tracker), (2, 3));
    let weaver = put(&mut g, p, "Brood Weaver", Zone::Battlefield);
    assert!(g.keywords(weaver).contains(Keywords::REACH));
    g.move_object(weaver, Zone::Graveyard);
    g.prepare_triggers();
    settle(&mut g);
    let spiders = tokens(&g, "Spider");
    assert_eq!(spiders.len(), 1);
    assert_eq!(stats(&g, spiders[0]), (1, 2));
    assert!(g.keywords(spiders[0]).contains(Keywords::REACH));
    assert_eq!(stats(&g, tracker), (4, 3));
}

#[test]
fn candlelit_cavalry_checks_three_distinct_powers_at_combat_and_again_on_resolution() {
    let p = Player::P1;
    let mut g = scenario(p);
    let cavalry = put(&mut g, p, "Candlelit Cavalry", Zone::Battlefield);
    put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let small = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    g.begin_step(Step::BeginCombat);
    g.prepare_triggers();
    assert!(g.state.stack.is_empty());
    g.add_counter(small, CounterKind::PlusOne, 1);
    g.begin_step(Step::BeginCombat);
    g.prepare_triggers();
    assert_eq!(g.state.stack.len(), 1);
    let mut lost = g.clone();
    lost.move_object(small, Zone::Hand);
    settle(&mut lost);
    assert!(!lost.keywords(cavalry).contains(Keywords::TRAMPLE));
    settle(&mut g);
    assert!(g.keywords(cavalry).contains(Keywords::TRAMPLE));
    g.finish_cleanup();
    assert!(!g.keywords(cavalry).contains(Keywords::TRAMPLE));
}
