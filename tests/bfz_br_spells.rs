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

#[test]
fn colorless_cast_triggers_use_the_spells_actual_color_and_resolve_before_it() {
    let p = Player::P1;
    let q = p.other();
    for name in ["Kozilek's Sentinel", "Molten Nursery", "Nettle Drone"] {
        let mut game = scenario(p);
        let source = put(&mut game, p, name, Zone::Battlefield);
        let activation = Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        };
        if name == "Nettle Drone" {
            game.state.objects[source as usize].summoning_sick = true;
            reject(&mut game, activation.clone());
            game.state.objects[source as usize].summoning_sick = false;
            act(&mut game, activation);
            if matches!(game.state.pending, Pending::PayCosts { .. }) {
                pay(&mut game);
            }
            settle(&mut game);
            assert_eq!(game.state.players[q.index()].damage_received_this_turn, 1);
            assert!(game.object_view(source).tapped);
        }
        let colored = put(&mut game, p, "Bear Cub", Zone::Hand);
        cast(&mut game, colored, None);
        assert_eq!(game.state.stack.len(), 1, "{name}");
        settle(&mut game);

        let vestige = put(&mut game, p, "Vestige of Emrakul", Zone::Hand);
        game.state.players[p.index()].mana = [0, 0, 0, 1, 0, 3];
        cast(&mut game, vestige, None);
        if name == "Molten Nursery" {
            act(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Player(q),
                },
            );
        }
        assert_eq!(game.object_view(vestige).colors, 0);
        assert_eq!(game.state.players[p.index()].mana, [0; 6]);
        assert_eq!(game.state.stack.len(), 2, "{name}");
        passes(&mut game);
        assert_eq!(game.object_view(vestige).zone, Zone::Stack);
        match name {
            "Kozilek's Sentinel" => assert_eq!(stats(&game, source), (2, 4)),
            "Molten Nursery" => {
                assert_eq!(game.state.players[q.index()].damage_received_this_turn, 1)
            }
            "Nettle Drone" => assert!(!game.object_view(source).tapped),
            _ => unreachable!(),
        }
        settle(&mut game);
        assert_eq!(stats(&game, vestige), (3, 4));
        assert_eq!(game.object_view(vestige).colors, 0);
    }
}

#[test]
fn vestige_of_emrakul_tramples_the_remaining_damage_through_a_blocker() {
    let p = Player::P0;
    let q = p.other();
    let mut game = scenario(p);
    let vestige = put(&mut game, p, "Vestige of Emrakul", Zone::Battlefield);
    let blocker = put(&mut game, q, "Bear Cub", Zone::Battlefield);
    assert!(game.keywords(vestige).contains(Keywords::TRAMPLE));
    game.begin_step(Step::BeginCombat);
    game.prepare_triggers();
    passes(&mut game);
    act(&mut game, Action::Attack { card: vestige });
    act(&mut game, Action::FinishAttackers);
    passes(&mut game);
    act(
        &mut game,
        Action::Block {
            blocker,
            attacker: vestige,
        },
    );
    act(&mut game, Action::FinishBlockers);
    passes(&mut game);
    if matches!(game.state.pending, Pending::Damage) {
        choose(
            &mut game,
            |action| matches!(action, Action::AssignDamage { target: Target::Card(card), amount: 2 } if *card == blocker),
        );
    }
    assert_eq!(game.state.players[q.index()].life, 19);
    assert_eq!(game.object_view(blocker).zone, Zone::Graveyard);
}

#[test]
fn swarm_surge_pumps_all_own_creatures_but_only_colorless_ones_gain_first_strike() {
    let p = Player::P1;
    let q = p.other();
    let mut game = scenario(p);
    let spell = put(&mut game, p, "Swarm Surge", Zone::Hand);
    let colored = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let colorless = put(&mut game, p, "Culling Drone", Zone::Battlefield);
    let enemy = put(&mut game, q, "Ornithopter", Zone::Battlefield);
    cast(&mut game, spell, None);
    settle(&mut game);
    assert_eq!(stats(&game, colored), (4, 2));
    assert_eq!(stats(&game, colorless), (4, 2));
    assert!(!game.keywords(colored).contains(Keywords::FIRST_STRIKE));
    assert!(game.keywords(colorless).contains(Keywords::FIRST_STRIKE));
    assert!(!game.keywords(enemy).contains(Keywords::FIRST_STRIKE));
    assert_eq!(stats(&game, enemy), (0, 2));
    let late = put(&mut game, p, "Ornithopter", Zone::Battlefield);
    assert_eq!(stats(&game, late), (0, 2));
    assert!(!game.keywords(late).contains(Keywords::FIRST_STRIKE));
    game.finish_cleanup();
    assert_eq!(stats(&game, colorless), (2, 2));
    assert!(!game.keywords(colorless).contains(Keywords::FIRST_STRIKE));
}

#[test]
fn complete_disregard_rechecks_the_target_creatures_live_power() {
    let p = Player::P1;
    let q = p.other();
    let mut root = scenario(p);
    let spell = put(&mut root, p, "Complete Disregard", Zone::Hand);
    let giant = put(&mut root, q, "Hill Giant", Zone::Battlefield);
    let huge = put(&mut root, q, "Colossal Dreadmaw", Zone::Battlefield);
    act(&mut root, Action::AnnounceCast { card: spell });
    reject(
        &mut root,
        Action::ChooseTarget {
            target: Target::Card(huge),
        },
    );
    act(
        &mut root,
        Action::ChooseTarget {
            target: Target::Card(giant),
        },
    );
    pay(&mut root);
    assert_eq!(root.object_view(spell).colors, 0);
    let mut pumped = root.clone();
    act(&mut pumped, Action::Pass);
    let growth = put(&mut pumped, q, "Giant Growth", Zone::Hand);
    cast(&mut pumped, growth, Some(Target::Card(giant)));
    settle(&mut pumped);
    assert_eq!(stats(&pumped, giant), (6, 6));
    assert!(pumped.on_battlefield(giant));
    settle(&mut root);
    assert_eq!(root.object_view(giant).zone, Zone::Exile);
}

#[test]
fn turn_against_steals_and_untaps_an_attacker_at_instant_speed_then_returns_it() {
    let p = Player::P1;
    let q = p.other();
    let mut game = scenario(q);
    let attacker = put(&mut game, q, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut game, p, "Turn Against", Zone::Hand);
    game.begin_step(Step::BeginCombat);
    game.prepare_triggers();
    passes(&mut game);
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    act(&mut game, Action::Pass);
    assert!(game.object_view(attacker).tapped);
    game.state.players[p.index()].mana = [0, 0, 0, 1, 0, 4];
    cast(&mut game, spell, Some(Target::Card(attacker)));
    settle(&mut game);
    assert_eq!(game.object_view(attacker).controller, p);
    assert!(!game.object_view(attacker).tapped);
    assert!(game.keywords(attacker).contains(Keywords::HASTE));
    assert!(game.state.attackers.is_empty());
    game.finish_cleanup();
    assert_eq!(game.object_view(attacker).controller, q);
    assert!(!game.keywords(attacker).contains(Keywords::HASTE));
}
