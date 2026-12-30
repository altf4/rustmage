//! Kicker, adapt, mana spent, upkeep costs and triggered combat effects.
use crate::flows::{advance, attack, resolve, start_step, tokens};
use crate::keywords::{pass_pair, pay_activation, triggered};
use crate::support::*;
use crate::triggered::play;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn kicker_triggers_only_if_paid() {
    for (name, total) in [
        ("Kor Sanctifiers", [2, 0, 0, 0, 0, 2]),
        ("Goblin Bushwhacker", [0, 0, 0, 2, 0, 0]),
        ("Citanul Woodreaders", [0, 0, 0, 0, 2, 4]),
        ("Heartstabber Mosquito", [0, 0, 2, 0, 0, 5]),
        ("Mold Shambler", [0, 0, 0, 0, 2, 4]),
        ("Oran-Rief Recluse", [0, 0, 0, 0, 2, 4]),
        ("Tempest Owl", [0, 2, 0, 0, 0, 5]),
        ("Torch Slinger", [0, 0, 0, 2, 0, 3]),
    ] {
        for kicked in [false, true] {
            let mut g = scenario(P);
            let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
            let target = match name {
                "Kor Sanctifiers" => "Manakin",
                "Mold Shambler" => "Forest",
                _ => "Shimmerscale Drake",
            };
            let enemy = put(&mut g, Q, target, Zone::Battlefield);
            let card = put(&mut g, P, name, Zone::Hand);
            g.state.players[P.index()].mana = total;
            act(&mut g, Action::AnnounceCast { card });
            act(&mut g, Action::ChooseKicker { pay: kicked });
            if kicked {
                act(&mut g, Action::PayCosts { payment: total });
            } else {
                pay(&mut g);
            }
            let targets = if !kicked || matches!(name, "Goblin Bushwhacker" | "Citanul Woodreaders")
            {
                vec![]
            } else if name == "Tempest Owl" {
                vec![Target::Card(ally), Target::Card(enemy), Target::Card(card)]
            } else {
                vec![Target::Card(enemy)]
            };
            triggered(&mut g, &targets);
            assert!(g.on_battlefield(card));
            match name {
                "Goblin Bushwhacker" => {
                    assert_eq!(stats(&g, ally), if kicked { (3, 2) } else { (2, 2) });
                    assert_eq!(g.keywords(card).contains(Keywords::HASTE), kicked);
                    assert_eq!(g.keywords(ally).contains(Keywords::HASTE), kicked);
                }
                "Citanul Woodreaders" => assert_eq!(
                    g.state.players[P.index()].cards_drawn_this_turn,
                    if kicked { 2 } else { 0 }
                ),
                "Tempest Owl" => {
                    for id in [ally, enemy, card] {
                        assert_eq!(g.object_view(id).tapped, kicked);
                    }
                }
                "Torch Slinger" => {
                    assert_eq!(g.object_view(enemy).damage, if kicked { 2 } else { 0 })
                }
                _ => assert_eq!(g.on_battlefield(enemy), !kicked, "{name}"),
            }
        }
    }
}

#[test]
fn upkeep_mana_costs_are_optional_but_not_free() {
    for (name, payment) in [
        ("Hungry Mist", [0, 0, 0, 0, 2, 0]),
        ("Phantasmal Forces", [0, 1, 0, 0, 0, 0]),
        ("School of Piranha", [0, 1, 0, 0, 0, 1]),
        ("Spindrift Drake", [0, 1, 0, 0, 0, 0]),
        ("Whipstitched Zombie", [0, 0, 1, 0, 0, 0]),
        ("Wild Leotau", [0, 0, 0, 0, 1, 0]),
    ] {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Battlefield);
        start_step(&mut g, Step::Upkeep);
        g.state.players[P.index()].mana = payment;
        pass_pair(&mut g);
        let mut skip = g.clone();
        act(&mut skip, Action::DeclineResolutionMana);
        resolve(&mut skip);
        assert_eq!(skip.object_view(id).zone, Zone::Graveyard, "{name}");
        act(&mut g, Action::PayResolutionMana { payment });
        resolve(&mut g);
        assert!(g.on_battlefield(id), "{name}");
        assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    }
}

#[test]
fn upkeep_effects_target_the_right_objects() {
    for name in [
        "Fledgling Djinn",
        "Kyren Sniper",
        "Spiteful Bully",
        "Weed-Pruner Poplar",
        "Vedalken Infuser",
    ] {
        let mut g = scenario(P);
        put(&mut g, P, name, Zone::Battlefield);
        let id = put(
            &mut g,
            P,
            if name == "Vedalken Infuser" {
                "Manakin"
            } else {
                "Shimmerscale Drake"
            },
            Zone::Battlefield,
        );
        start_step(&mut g, Step::Upkeep);
        let aim = match name {
            "Fledgling Djinn" => None,
            "Kyren Sniper" => Some(Target::Player(Q)),
            _ => Some(Target::Card(id)),
        };
        triggered(&mut g, aim.as_slice());
        match name {
            "Fledgling Djinn" => assert_eq!(g.state.players[P.index()].life, 19),
            "Kyren Sniper" => assert_eq!(g.state.players[Q.index()].life, 19),
            "Spiteful Bully" => assert_eq!(g.object_view(id).damage, 3),
            "Weed-Pruner Poplar" => assert_eq!(stats(&g, id), (2, 3)),
            _ => assert_eq!(
                g.object_view(id).counters,
                Counters::of(CounterKind::Charge, 1)
            ),
        }
    }
}

#[test]
fn death_cost_is_offered_after_a_target_is_locked() {
    for (name, payment) in [
        ("Carrion Thrash", [0, 0, 0, 0, 0, 2]),
        ("Drainpipe Vermin", [0, 0, 1, 0, 0, 0]),
        ("Insidious Bookworms", [0, 0, 1, 0, 0, 1]),
        ("Merfolk Seer", [0, 1, 0, 0, 0, 1]),
    ] {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Battlefield);
        let bear = put(&mut g, P, "Bear Cub", Zone::Graveyard);
        let foe = put(&mut g, Q, "Plains", Zone::Hand);
        g.state.players[P.index()].mana = payment;
        g.move_object(id, Zone::Graveyard);
        g.prepare_triggers();
        if name != "Merfolk Seer" {
            let target = if name == "Carrion Thrash" {
                Target::Card(bear)
            } else {
                Target::Player(Q)
            };
            act(&mut g, Action::ChooseTarget { target });
        }
        pass_pair(&mut g);
        let mut skip = g.clone();
        act(&mut skip, Action::DeclineResolutionMana);
        resolve(&mut skip);
        assert_eq!(skip.object_view(bear).zone, Zone::Graveyard);
        assert_eq!(skip.object_view(foe).zone, Zone::Hand);
        act(&mut g, Action::PayResolutionMana { payment });
        triggered(&mut g, &[]);
        match name {
            "Carrion Thrash" => assert_eq!(g.object_view(bear).zone, Zone::Hand),
            "Merfolk Seer" => assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 1),
            _ => assert_eq!(g.object_view(foe).zone, Zone::Graveyard),
        }
    }
}

#[test]
fn adapt_only_adds_counters_when_none_are_present() {
    for (name, payment, n) in [
        ("Dreamdrinker Vampire", [0, 0, 1, 0, 0, 1], 1),
        ("Evolution Witness", [0, 0, 0, 0, 1, 1], 2),
        ("Expanding Ooze", [0, 0, 1, 0, 1, 0], 1),
        ("Fetid Gargantua", [0, 0, 1, 0, 0, 2], 2),
        ("Knighted Myr", [1, 0, 0, 0, 0, 2], 1),
    ] {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Battlefield);
        let card = put(&mut g, P, "Island", Zone::Graveyard);
        pay_activation(&mut g, id, 0, payment, None);
        triggered(
            &mut g,
            (name == "Evolution Witness")
                .then_some(Target::Card(card))
                .as_slice(),
        );
        assert_eq!(g.object_view(id).counters.plus_one, n, "{name}");
        pay_activation(&mut g, id, 0, payment, None);
        resolve(&mut g);
        assert_eq!(g.object_view(id).counters.plus_one, n, "{name}");
        match name {
            "Dreamdrinker Vampire" => assert!(g.keywords(id).contains(Keywords::MENACE)),
            "Evolution Witness" => assert_eq!(g.object_view(card).zone, Zone::Hand),
            "Expanding Ooze" => {
                attack(&mut g, id);
                triggered(&mut g, &[Target::Card(id)]);
                assert_eq!(g.object_view(id).counters.plus_one, 2);
            }
            "Fetid Gargantua" => {
                assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 2);
                assert_eq!(g.state.players[P.index()].life, 18);
            }
            _ => assert!(g.keywords(id).contains(Keywords::DOUBLE_STRIKE)),
        }
    }
}

#[test]
fn off_color_payments_control_entry_triggers() {
    for (name, color) in [
        ("Gruul Scrapper", 3),
        ("Ogre Savant", 1),
        ("Shrieking Grotesque", 2),
        ("Steamcore Weird", 3),
        ("Tin Street Hooligan", 4),
    ] {
        for paid in [false, true] {
            let mut g = scenario(P);
            let (mut payment, generic) = Card::from_name(name).unwrap().cost();
            payment[color] = u32::from(paid);
            payment[5] = generic - u32::from(paid);
            g.state.players[P.index()].mana = payment;
            let foe = put(&mut g, Q, "Manakin", Zone::Battlefield);
            let hand = put(&mut g, Q, "Island", Zone::Hand);
            let card = play(&mut g, name);
            let aim = match name {
                _ if !paid => None,
                "Gruul Scrapper" => None,
                "Steamcore Weird" | "Shrieking Grotesque" => Some(Target::Player(Q)),
                _ => Some(Target::Card(foe)),
            };
            triggered(&mut g, aim.as_slice());
            match name {
                "Gruul Scrapper" => assert_eq!(g.keywords(card).contains(Keywords::HASTE), paid),
                "Ogre Savant" => assert_eq!(
                    g.object_view(foe).zone,
                    if paid { Zone::Hand } else { Zone::Battlefield }
                ),
                "Shrieking Grotesque" => assert_eq!(
                    g.object_view(hand).zone,
                    if paid { Zone::Graveyard } else { Zone::Hand }
                ),
                "Steamcore Weird" => {
                    assert_eq!(g.state.players[Q.index()].life, if paid { 18 } else { 20 })
                }
                _ => assert_eq!(
                    g.object_view(foe).zone,
                    if paid {
                        Zone::Graveyard
                    } else {
                        Zone::Battlefield
                    }
                ),
            }
        }
    }
}

#[test]
fn coal_stoker_refunds_only_a_cast_from_hand() {
    let mut g = scenario(P);
    g.state.players[P.index()].mana = [0, 0, 0, 1, 0, 3];
    let card = play(&mut g, "Coal Stoker");
    resolve(&mut g);
    assert_eq!(g.state.players[P.index()].mana, [0, 0, 0, 3, 0, 0]);
    g.move_object(card, Zone::Graveyard);
    // Spend Coal Stoker’s tagged red mana as the generic portion of the cost.
    g.state.players[P.index()].mana[0] = 1;
    let spell = put(&mut g, P, "Breath of Life", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(card)));
    resolve(&mut g);
    assert!(g.on_battlefield(card));
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
}

#[test]
fn creature_damage_prevents_one_untap() {
    for name in ["Kashi-Tribe Warriors", "Mercurial Kite", "Orochi Ranger"] {
        let mut g = scenario(P);
        let attacker = put(&mut g, P, name, Zone::Battlefield);
        let blocker = put(&mut g, Q, "Shimmerscale Drake", Zone::Battlefield);
        attack(&mut g, attacker);
        advance(&mut g, |g| g.state.pending == Pending::Blockers);
        act(&mut g, Action::Block { attacker, blocker });
        act(&mut g, Action::FinishBlockers);
        advance(&mut g, |g| g.state.step == Step::CombatDamage);
        resolve(&mut g);
        assert!(g.object_view(blocker).tapped, "{name}");
        g.state.active = Q;
        assert!(!g.untap_active_player());
        assert!(g.object_view(blocker).tapped);
        assert!(!g.untap_active_player());
        assert!(!g.object_view(blocker).tapped);
    }
}

#[test]
fn the_exact_departed_object_moves_only_once() {
    for (name, zone) in [
        ("Cyclopean Mummy", Zone::Exile),
        ("Mortus Strider", Zone::Hand),
        ("Immortal Phoenix", Zone::Hand),
        ("Undying Beast", Zone::Library),
    ] {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Battlefield);
        g.move_object(id, Zone::Graveyard);
        g.prepare_triggers();
        let mut stale = g.clone();
        stale.move_object(id, Zone::Hand);
        stale.move_object(id, Zone::Graveyard);
        resolve(&mut stale);
        assert_eq!(stale.object_view(id).zone, Zone::Graveyard);
        resolve(&mut g);
        assert_eq!(g.object_view(id).zone, zone, "{name}");
        if zone == Zone::Library {
            assert_eq!(g.state.players[P.index()].library.last(), Some(&id));
        }
    }
}

#[test]
fn combat_triggers_modify_the_attack_or_block() {
    for name in [
        "Cavalry Pegasus",
        "Drelnoch",
        "Fog Elemental",
        "Graven Abomination",
        "Groffskithur",
        "Leery Fogbeast",
        "Marching Duodrone",
        "Mirkwood Spider",
        "Mortis Dogs",
    ] {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Battlefield);
        let ally = put(
            &mut g,
            P,
            if name == "Mirkwood Spider" {
                "Boomerang, Blade Flinger"
            } else {
                "Woodland Changeling"
            },
            Zone::Battlefield,
        );
        let blocker = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let grave = if name == "Groffskithur" {
            put(&mut g, P, name, Zone::Graveyard)
        } else {
            put(&mut g, Q, "Island", Zone::Graveyard)
        };
        advance(&mut g, |g| g.state.pending == Pending::Attackers);
        act(&mut g, Action::Attack { card: id });
        if name == "Cavalry Pegasus" {
            act(&mut g, Action::Attack { card: ally });
        }
        act(&mut g, Action::FinishAttackers);
        let aim = match name {
            "Graven Abomination" => Some(Target::Card(grave)),
            "Mirkwood Spider" => Some(Target::Card(ally)),
            _ => None,
        };
        triggered(&mut g, aim.as_slice());
        if matches!(name, "Drelnoch" | "Groffskithur" | "Leery Fogbeast") {
            advance(&mut g, |g| g.state.pending == Pending::Blockers);
            act(
                &mut g,
                Action::Block {
                    attacker: id,
                    blocker,
                },
            );
            act(&mut g, Action::FinishBlockers);
            triggered(
                &mut g,
                (name == "Groffskithur")
                    .then_some(Target::Card(grave))
                    .as_slice(),
            );
        }
        match name {
            "Cavalry Pegasus" => assert!(g.keywords(ally).contains(Keywords::FLYING)),
            "Drelnoch" => assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 2),
            "Fog Elemental" => {
                assert!(g.on_battlefield(id));
                advance(&mut g, |g| g.state.step == Step::EndCombat);
                resolve(&mut g);
                assert_eq!(g.object_view(id).zone, Zone::Graveyard);
            }
            "Graven Abomination" => assert_eq!(g.object_view(grave).zone, Zone::Exile),
            "Groffskithur" => assert_eq!(g.object_view(grave).zone, Zone::Hand),
            "Leery Fogbeast" => {
                advance(&mut g, |g| g.state.step == Step::CombatDamage);
                for body in [id, blocker] {
                    assert!(g.on_battlefield(body));
                    assert_eq!(g.object_view(body).damage, 0);
                }
            }
            "Marching Duodrone" => {
                for p in [P, Q] {
                    assert_eq!(tokens(&g, p, crate::flows::TREASURE).len(), 1);
                }
            }
            "Mirkwood Spider" => assert!(g.keywords(ally).contains(Keywords::DEATHTOUCH)),
            _ => {
                assert_eq!(stats(&g, id), (4, 2));
                g.move_object(id, Zone::Graveyard);
                triggered(&mut g, &[Target::Player(Q)]);
                assert_eq!(g.state.players[Q.index()].life, 16);
            }
        }
    }
}

#[test]
fn attacking_lets_us_pay_white_mana() {
    for name in ["Haazda Snare Squad", "Order of the Golden Cricket"] {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Battlefield);
        let foe = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        attack(&mut g, id);
        if name == "Haazda Snare Squad" {
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(foe),
                },
            );
        }
        let payment = [1, 0, 0, 0, 0, 0];
        g.state.players[P.index()].mana = payment;
        pass_pair(&mut g);
        let mut skip = g.clone();
        act(&mut skip, Action::DeclineResolutionMana);
        resolve(&mut skip);
        assert!(!skip.object_view(foe).tapped);
        assert!(!skip.keywords(id).contains(Keywords::FLYING));
        act(&mut g, Action::PayResolutionMana { payment });
        resolve(&mut g);
        assert_eq!(g.object_view(foe).tapped, name == "Haazda Snare Squad");
        assert_eq!(
            g.keywords(id).contains(Keywords::FLYING),
            name == "Order of the Golden Cricket"
        );
    }
}

#[test]
fn combat_can_force_a_land_sacrifice() {
    for (name, loser) in [("Ruinous Minotaur", P), ("Thresher Beast", Q)] {
        let mut g = scenario(P);
        let attacker = put(&mut g, P, name, Zone::Battlefield);
        let land = put(&mut g, loser, "Forest", Zone::Battlefield);
        let blocker = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        attack(&mut g, attacker);
        if loser == P {
            advance(&mut g, |g| g.state.step == Step::CombatDamage);
            assert_eq!(g.state.players[Q.index()].life, 15);
        } else {
            advance(&mut g, |g| g.state.pending == Pending::Blockers);
            act(&mut g, Action::Block { attacker, blocker });
            act(&mut g, Action::FinishBlockers);
        }
        pass_pair(&mut g);
        let object = g.object_ref(land);
        act(&mut g, Action::Sacrifice { object });
        resolve(&mut g);
        assert_eq!(g.object_view(land).zone, Zone::Graveyard);
    }
}

#[test]
fn bloodmad_vampire_can_be_cast_for_madness_and_grow() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Seize the Spoils", Zone::Hand);
    let id = put(&mut g, P, "Bloodmad Vampire", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    let object = g.object_ref(id);
    act(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    assert_eq!(g.object_view(id).zone, Zone::Exile);
    let payment = [0, 0, 0, 1, 0, 1];
    g.state.players[P.index()].mana = payment;
    pass_pair(&mut g);
    let object = g.object_ref(id);
    act(
        &mut g,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    act(&mut g, Action::PayCosts { payment });
    if g.legal_actions().contains(&Action::FinishResolutionCasts) {
        act(&mut g, Action::FinishResolutionCasts);
    }
    assert_eq!(
        g.state.stack.last().unwrap().cast.unwrap().method,
        CastMethod::Madness
    );
    settle(&mut g);
    assert!(g.on_battlefield(id));
    let mut g = scenario(P);
    let id = put(&mut g, P, "Bloodmad Vampire", Zone::Battlefield);
    attack(&mut g, id);
    advance(&mut g, |g| g.state.step == Step::CombatDamage);
    resolve(&mut g);
    assert_eq!(g.state.players[Q.index()].life, 16);
    assert_eq!(stats(&g, id), (5, 2));
}

#[test]
fn bloodwater_entity_returns_a_spell_then_grows() {
    let mut g = scenario(P);
    let old = put(&mut g, P, "Shock", Zone::Graveyard);
    let id = play(&mut g, "Bloodwater Entity");
    triggered(&mut g, &[Target::Card(old)]);
    assert_eq!(g.state.players[P.index()].library.last(), Some(&old));
    let spell = put(&mut g, P, "Shock", Zone::Hand);
    cast(&mut g, spell, Some(Target::Player(Q)));
    resolve(&mut g);
    assert_eq!(stats(&g, id), (3, 3));
}

#[test]
fn dreamcatcher_sacrifices_for_a_spirit_spell() {
    let mut g = scenario(P);
    let id = put(&mut g, P, "Dreamcatcher", Zone::Battlefield);
    play(&mut g, "Bear Cub");
    resolve(&mut g);
    assert!(g.on_battlefield(id));
    play(&mut g, "Woodland Changeling");
    triggered(&mut g, &[]);
    assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 1);
}

#[test]
fn eyeblight_cullers_create_warriors_and_mill() {
    let mut g = scenario(P);
    let id = put(&mut g, P, "Eyeblight Cullers", Zone::Battlefield);
    let before = g.state.players[P.index()].library.len();
    g.move_object(id, Zone::Graveyard);
    resolve(&mut g);
    let elves = tokens(&g, P, Card::from_catalogue_id(5310));
    assert_eq!(elves.len(), 3);
    for elf in elves {
        assert_eq!(stats(&g, elf), (1, 1));
        assert!(g.has_subtype(elf, "Elf") && g.has_subtype(elf, "Warrior"));
    }
    assert_eq!(g.state.players[P.index()].library.len(), before - 3);
}

#[test]
fn unearthed_bomber_deals_damage_then_leaves_goblins() {
    let mut g = scenario(P);
    let id = put(&mut g, P, "Kathari Bomber", Zone::Graveyard);
    pay_activation(&mut g, id, 0, [0, 0, 1, 1, 0, 3], None);
    resolve(&mut g);
    assert!(g.on_battlefield(id));
    attack(&mut g, id);
    advance(&mut g, |g| g.state.step == Step::CombatDamage);
    resolve(&mut g);
    assert_eq!(g.state.players[Q.index()].life, 18);
    assert_eq!(g.object_view(id).zone, Zone::Exile);
    assert_eq!(tokens(&g, P, Card::from_catalogue_id(5324)).len(), 2);
}

#[test]
fn convoke_can_pay_the_colored_cost_with_a_creature() {
    for (name, ally, contribution, amount) in [
        (
            "Conclave Phalanx",
            "Savannah Lions",
            ConvokeContribution::White,
            4,
        ),
        ("Living Totem", "Bear Cub", ConvokeContribution::Green, 3),
    ] {
        let mut g = scenario(P);
        let id = put(&mut g, P, ally, Zone::Battlefield);
        let card = put(&mut g, P, name, Zone::Hand);
        let payment = [0, 0, 0, 0, 0, amount];
        g.state.players[P.index()].mana = payment;
        act(&mut g, Action::AnnounceCast { card });
        act(&mut g, Action::BeginConvoke);
        let object = g.object_ref(id);
        act(
            &mut g,
            Action::ChooseConvoker {
                object,
                contribution,
            },
        );
        act(&mut g, Action::PayCosts { payment });
        triggered(
            &mut g,
            (name == "Living Totem")
                .then_some(Target::Card(id))
                .as_slice(),
        );
        assert!(g.object_view(id).tapped);
        assert_eq!(
            g.state.players[P.index()].life,
            if name == "Living Totem" { 20 } else { 22 }
        );
        assert_eq!(
            g.object_view(id).counters.plus_one,
            u64::from(name == "Living Totem")
        );
    }
}

#[test]
fn ossuary_rats_count_only_creature_cards_in_our_graveyard() {
    let mut g = scenario(P);
    for (p, name) in [
        (P, "Bear Cub"),
        (P, "Bear Cub"),
        (Q, "Bear Cub"),
        (P, "Island"),
    ] {
        put(&mut g, p, name, Zone::Graveyard);
    }
    let foe = put(&mut g, Q, "Shimmerscale Drake", Zone::Battlefield);
    play(&mut g, "Ossuary Rats");
    triggered(&mut g, &[Target::Card(foe)]);
    assert_eq!(g.object_view(foe).damage, 2);
}

#[test]
fn poisonbelly_ogre_makes_the_entrant_controller_lose_life() {
    for player in [P, Q] {
        let mut g = scenario(player);
        put(&mut g, P, "Poisonbelly Ogre", Zone::Battlefield);
        let id = put(&mut g, player, "Bear Cub", Zone::Hand);
        cast(&mut g, id, None);
        resolve(&mut g);
        assert_eq!(g.state.players[player.index()].life, 19);
        assert_eq!(g.state.players[player.other().index()].life, 20);
    }

    // Steal the entrant while the Ogre trigger waits. Both the live creature
    // and its last battlefield incarnation must point to the thief.
    let mut g = scenario(P);
    put(&mut g, P, "Poisonbelly Ogre", Zone::Battlefield);
    let steal = put(&mut g, Q, "Caught Red-Handed", Zone::Hand);
    let shock = put(&mut g, P, "Shock", Zone::Hand);
    let bear = play(&mut g, "Bear Cub");
    pass_pair(&mut g);
    act(&mut g, Action::Pass);
    cast(&mut g, steal, Some(Target::Card(bear)));
    pass_pair(&mut g);
    assert_eq!(g.object_view(bear).controller, Q);
    let mut live = g.clone();
    resolve(&mut live);
    assert_eq!(live.state.players[Q.index()].life, 19);
    assert_eq!(live.state.players[P.index()].life, 20);
    cast(&mut g, shock, Some(Target::Card(bear)));
    pass_pair(&mut g);
    assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
    resolve(&mut g);
    assert_eq!(g.state.players[Q.index()].life, 19);
    assert_eq!(g.state.players[P.index()].life, 20);
}
