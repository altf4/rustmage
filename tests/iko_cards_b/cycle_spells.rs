use crate::cycling::cycle;
use crate::flows::{advance, apply_raw_and_index, attack, checkpoint, choose_targets, resolve};
use crate::{cast_named, next_turn, passes, play, support::*};
use rustmage_core::{cards::*, engine::*};

#[test]
fn generic_cycles_discard_and_pay_their_exact_price_without_spell_targets_or_modes() {
    for (name, cost) in [
        ("Easy Prey", 2),
        ("Memory Leak", 1),
        ("Suffocating Fumes", 2),
        ("Footfall Crater", 1),
        ("Go for Blood", 1),
        ("Drannith Stinger", 1),
        ("Lava Serpent", 2),
        ("Raking Claws", 2),
        ("Rooting Moloch", 2),
        ("Shredded Sails", 2),
        ("Unpredictable Cyclone", 2),
    ] {
        let p = Player::P1;
        let mut g = scenario(p);
        let card = put(&mut g, p, name, Zone::Hand);
        g.state.players[1].mana = [0, 0, 0, 0, 0, cost - 1];
        reject(
            &mut g,
            Action::AnnounceActivate {
                card,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        g.state.players[1].mana = [0, 0, 0, 0, 0, cost];
        cycle(&mut g, card);
        assert_eq!(g.state.players[1].mana, [0; 6], "{name}");
        assert_eq!(g.state.players[1].cards_drawn_this_turn, 0);
        assert_eq!(g.observe(p.other()).cycling_history[0].name, name);
        settle(&mut g);
        assert_eq!(g.state.players[1].cards_drawn_this_turn, 1, "{name}");
    }
}

#[test]
fn easy_prey_checks_mana_value_and_fumes_only_shrinks_the_current_enemy_cohort() {
    let p = Player::P0;
    let mut g = scenario(p);
    let own = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let small = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let large = put(&mut g, p.other(), "Gloom Pangolin", Zone::Battlefield);
    let fragile = put(&mut g, p.other(), "Llanowar Elves", Zone::Battlefield);
    let prey = put(&mut g, p, "Easy Prey", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: prey });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(large),
        },
    );
    assert!(g.legal_actions().contains(&Action::ChooseTarget {
        target: Target::Card(own)
    }));
    choose_targets(&mut g, &[Target::Card(small)]);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(small).zone, Zone::Graveyard);
    g.add_counter(large, CounterKind::Hexproof, 1);
    play(&mut g, "Suffocating Fumes", None);
    assert_eq!(g.object_view(fragile).zone, Zone::Graveyard);
    assert_eq!(stats(&g, large), (0, 4));
    assert_eq!(stats(&g, own), (2, 2));
    let newcomer = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    assert_eq!(stats(&g, newcomer), (2, 2));
    next_turn(&mut g);
    assert_eq!(stats(&g, large), (1, 5));
}

#[test]
fn memory_leak_reveals_first_then_makes_one_mandatory_pick_across_two_enemy_zones() {
    let p = Player::P1;
    for has_hand in [false, true] {
        let mut g = scenario(p);
        let land = put(&mut g, p.other(), "Scene of the Crime", Zone::Hand);
        let hand = has_hand.then(|| put(&mut g, p.other(), "Grizzly Bears", Zone::Hand));
        let grave = put(&mut g, p.other(), "Shock", Zone::Graveyard);
        let own = put(&mut g, p, "Shock", Zone::Graveyard);
        let card = put(&mut g, p, "Memory Leak", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card });
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Player(p),
            },
        );
        choose_targets(&mut g, &[Target::Player(p.other())]);
        pay(&mut g);
        assert!(!g.observe(p).known_hand.contains(&g.object_ref(land)));
        passes(&mut g);
        let candidates = hand
            .into_iter()
            .chain([grave])
            .map(|id| g.object_ref(id))
            .collect::<Vec<_>>();
        for viewer in [p, p.other()] {
            let view = g.observe(viewer);
            assert!(view.known_hand.contains(&g.object_ref(land)));
            let choice = view.hand_choice.unwrap();
            assert_eq!(choice.candidates, candidates);
            assert_eq!(choice.required, 1);
            assert!(!choice.optional);
        }
        for object in [None, Some(g.object_ref(land)), Some(g.object_ref(own))] {
            reject(&mut g, Action::ChooseHandCard { object });
        }
        for chosen in hand.into_iter().chain([grave]) {
            let mut child = g.clone();
            let action = Action::ChooseHandCard {
                object: Some(child.object_ref(chosen)),
            };
            apply_raw_and_index(&mut child, action);
            resolve(&mut child);
            assert_eq!(child.object_view(chosen).zone, Zone::Exile);
            assert_eq!(child.object_view(land).zone, Zone::Hand);
            if let Some(other) = hand {
                let untouched = if other == chosen { grave } else { other };
                assert_eq!(
                    child.object_view(untouched).zone,
                    g.object_view(untouched).zone
                );
            }
        }
    }
}

#[test]
fn crater_grants_the_land_controller_an_independent_tap_ability() {
    let p = Player::P0;
    let mut g = scenario(p);
    let land = put(&mut g, p.other(), "Forest", Zone::Battlefield);
    let creature = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let aura = put(&mut g, p, "Footfall Crater", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: aura });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(creature),
        },
    );
    choose_targets(&mut g, &[Target::Card(land)]);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(land)));
    let activate = Action::AnnounceAttachedAbility {
        grantor: g.object_ref(aura),
        ability: 1,
    };
    reject(&mut g, activate.clone());
    act(&mut g, Action::Pass);
    let mut mana = g.clone();
    act(&mut mana, Action::TapMana { card: land });
    assert_eq!(mana.state.players[1].mana[4], 9);
    reject(&mut mana, activate.clone());
    act(&mut g, activate);
    choose_targets(&mut g, &[Target::Card(creature)]);
    pay(&mut g);
    assert!(g.object_view(land).tapped);
    assert!(!g.object_view(aura).tapped);
    g.move_object(aura, Zone::Graveyard);
    settle(&mut g);
    let granted = Keywords::TRAMPLE.union(Keywords::HASTE);
    assert!(g.keywords(creature).contains(granted));
    next_turn(&mut g);
    assert!(!g.keywords(creature).intersects(granted));
}

#[test]
fn go_for_blood_rechecks_control_and_uses_the_fighters_abilities() {
    let p = Player::P0;
    let mut g = scenario(p);
    let ours = put(&mut g, p, "Gloom Pangolin", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Lava Serpent", Zone::Battlefield);
    g.add_counter(ours, CounterKind::Deathtouch, 1);
    g.add_counter(enemy, CounterKind::Lifelink, 1);
    let card = put(&mut g, p, "Go for Blood", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(ours),
        },
    );
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(ours),
        },
    );
    choose_targets(&mut g, &[Target::Card(enemy)]);
    pay(&mut g);
    let mut stolen = g.clone();
    stolen.change_controller(stolen.object_ref(enemy), p);
    settle(&mut stolen);
    for id in [ours, enemy] {
        assert_eq!(stolen.object_view(id).zone, Zone::Battlefield);
        assert_eq!(stolen.object_view(id).damage, 0);
    }
    settle(&mut g);
    for id in [ours, enemy] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    assert_eq!(g.state.players[1].life, 25);
}

#[test]
fn raking_claws_grants_two_damage_steps_for_this_combat() {
    let mut g = scenario(Player::P1);
    let card = put(&mut g, Player::P1, "Frenzied Raptor", Zone::Battlefield);
    play(&mut g, "Raking Claws", Some(Target::Card(card)));
    attack(&mut g, card);
    advance(&mut g, |g| g.state.step == Step::FirstStrikeDamage);
    assert_eq!(g.state.players[0].life, 16);
    advance(&mut g, |g| g.state.step == Step::Main2);
    assert_eq!(g.state.players[0].life, 12);
    next_turn(&mut g);
    assert!(!g.keywords(card).contains(Keywords::DOUBLE_STRIKE));
}

#[test]
fn shredded_sails_checks_the_selected_mode_and_rechecks_flying() {
    let p = Player::P0;
    let mut g = scenario(p);
    let artifact = put(&mut g, p.other(), "Myr Kinsmith", Zone::Battlefield);
    let flyer = put(&mut g, p.other(), "Gloom Pangolin", Zone::Battlefield);
    g.add_counter(flyer, CounterKind::Flying, 1);
    let spell = put(&mut g, p, "Shredded Sails", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    let mut destroy = g.clone();
    act(&mut destroy, Action::ChooseMode { mode: 0 });
    reject(
        &mut destroy,
        Action::ChooseTarget {
            target: Target::Card(flyer),
        },
    );
    choose_targets(&mut destroy, &[Target::Card(artifact)]);
    pay(&mut destroy);
    settle(&mut destroy);
    assert_eq!(destroy.object_view(artifact).zone, Zone::Graveyard);

    act(&mut g, Action::ChooseMode { mode: 1 });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(artifact),
        },
    );
    choose_targets(&mut g, &[Target::Card(flyer)]);
    pay(&mut g);
    let mut grounded = g.clone();
    grounded.pay_counters(flyer, &Counters::of(CounterKind::Flying, 1));
    settle(&mut grounded);
    assert_eq!(grounded.object_view(flyer).damage, 0);
    settle(&mut g);
    assert_eq!(g.object_view(flyer).damage, 4);
}

#[test]
fn moloch_exiles_only_own_cyclers_and_extends_normal_play_through_the_next_turn() {
    let p = Player::P1;
    let mut g = scenario(p);
    let land = put(&mut g, p, "Jetmir's Garden", Zone::Graveyard);
    let typecycler = put(&mut g, p, "Timberland Ancient", Zone::Graveyard);
    let creature = put(&mut g, p, "Lava Serpent", Zone::Graveyard);
    let discard = put(&mut g, p, "Waker of Waves", Zone::Graveyard);
    let opposing = put(&mut g, p.other(), "Lava Serpent", Zone::Graveyard);
    let moloch = cast_named(&mut g, "Rooting Moloch", None);
    checkpoint(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    assert_eq!(stats(&g, moloch), (4, 4));
    assert!(g.legal_actions().contains(&Action::ChooseTarget {
        target: Target::Card(typecycler)
    }));
    for card in [discard, opposing] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    let mut land_play = g.clone();
    choose_targets(&mut land_play, &[Target::Card(land)]);
    resolve(&mut land_play);
    assert_eq!(land_play.object_view(land).zone, Zone::Exile);
    let mut used = land_play.clone();
    let spare = put(&mut used, p, "Forest", Zone::Hand);
    act(&mut used, Action::PlayLand { card: spare });
    reject(&mut used, Action::PlayLand { card: land });
    act(&mut land_play, Action::PlayLand { card: land });
    assert_eq!(land_play.object_view(land).zone, Zone::Battlefield);
    assert!(land_play.object_view(land).tapped);
    choose_targets(&mut g, &[Target::Card(creature)]);
    resolve(&mut g);
    assert_eq!(g.object_view(creature).zone, Zone::Exile);
    g.move_object(moloch, Zone::Graveyard);
    let cast = Action::AnnounceExile { card: creature };
    g.state.players[1].mana = [0; 6];
    reject(&mut g, cast.clone());
    next_turn(&mut g);
    act(&mut g, Action::Pass);
    g.state.players[1].mana = [0, 0, 0, 1, 0, 5];
    reject(&mut g, cast.clone());
    act(&mut g, Action::Pass);
    next_turn(&mut g);
    advance(&mut g, |g| g.state.step == Step::Main1);
    g.state.players[1].mana = [0, 0, 0, 1, 0, 5];
    let mut expired = g.clone();
    next_turn(&mut expired);
    next_turn(&mut expired);
    advance(&mut expired, |g| g.state.step == Step::Main1);
    expired.state.players[1].mana = [0, 0, 0, 1, 0, 5];
    reject(&mut expired, cast.clone());
    act(&mut g, cast);
    pay(&mut g);
    resolve(&mut g);
    assert_eq!(g.object_view(creature).zone, Zone::Battlefield);
    assert_eq!(g.state.players[1].mana, [0; 6]);
}

#[test]
fn cyclone_replaces_only_a_nonland_cycling_draw_and_can_cast_the_first_match() {
    let p = Player::P0;
    let mut g = scenario(p);
    play(&mut g, "Unpredictable Cyclone", None);
    let land = put(&mut g, p, "Jetmir's Garden", Zone::Hand);
    cycle(&mut g, land);
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    g.draw_many_interruptible(p, 1);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 2);
    let mut no_match = g.clone();
    let none = put(&mut no_match, p, "Drannith Stinger", Zone::Hand);
    cycle(&mut no_match, none);
    settle(&mut no_match);
    assert_eq!(no_match.state.players[0].cards_drawn_this_turn, 2);
    assert_eq!(no_match.state.players[0].library.len(), 6);
    assert_eq!(no_match.observe(p.other()).zone_reveals.len(), 6);

    let under = put(&mut g, p, "Murder", Zone::Library);
    let hit = put(&mut g, p, "Lightning Strike", Zone::Library);
    let miss = put(&mut g, p, "Frenzied Raptor", Zone::Library);
    let card = put(&mut g, p, "Raking Claws", Zone::Hand);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 2];
    cycle(&mut g, card);
    passes(&mut g);
    assert_eq!(g.object_view(hit).zone, Zone::Exile);
    assert_eq!(g.object_view(miss).zone, Zone::Exile);
    assert_eq!(g.top_library_card(p), Some(under));
    let mut declined = g.clone();
    apply_raw_and_index(&mut declined, Action::FinishResolutionCasts);
    settle(&mut declined);
    assert_eq!(declined.top_library_card(p), Some(under));
    let bottom = &declined.state.players[0].library[..2];
    assert!(bottom.contains(&miss) && bottom.contains(&hit));
    assert_eq!(declined.state.players[0].cards_drawn_this_turn, 2);
    let invalid = Action::CastExiledDuringResolution {
        object: g.object_ref(miss),
        face: CastFace::Normal,
    };
    reject(&mut g, invalid);
    let free = Action::CastExiledDuringResolution {
        object: g.object_ref(hit),
        face: CastFace::Normal,
    };
    apply_raw_and_index(&mut g, free);
    choose_targets(&mut g, &[Target::Player(p.other())]);
    pay(&mut g);
    if matches!(g.state.pending, Pending::ResolutionCasts { .. }) {
        act(&mut g, Action::FinishResolutionCasts);
    }
    assert_eq!(g.state.stack.last().unwrap().cast.unwrap().payment, [0; 6]);
    settle(&mut g);
    assert_eq!(g.object_view(hit).zone, Zone::Graveyard);
    assert_eq!(g.state.players[0].library[0], miss);
    assert_eq!(g.state.players[1].life, 17);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 2);
}

#[test]
fn cyclone_accepts_a_single_shared_card_type_but_still_requires_additional_costs() {
    let p = Player::P1;
    let mut root = scenario(p);
    put(&mut root, p, "Unpredictable Cyclone", Zone::Battlefield);
    for (cycler, hit) in [
        ("Wreck Remover", "Grizzly Bears"),
        ("Wreck Remover", "Swiftfoot Boots"),
        ("Unpredictable Cyclone", "Doubling Season"),
    ] {
        let mut g = root.clone();
        let found = put(&mut g, p, hit, Zone::Library);
        let card = put(&mut g, p, cycler, Zone::Hand);
        cycle(&mut g, card);
        passes(&mut g);
        assert!(
            g.legal_actions()
                .contains(&Action::CastExiledDuringResolution {
                    object: g.object_ref(found),
                    face: CastFace::Normal
                }),
            "{hit}"
        );
        act(&mut g, Action::FinishResolutionCasts);
        settle(&mut g);
        assert_eq!(g.state.players[1].library[0], found);
    }
    let found = put(&mut root, p, "Village Rites", Zone::Library);
    let cycled = put(&mut root, p, "Easy Prey", Zone::Hand);
    cycle(&mut root, cycled);
    passes(&mut root);
    assert!(
        !root
            .legal_actions()
            .iter()
            .any(|a| matches!(a, Action::CastExiledDuringResolution { .. }))
    );
    if matches!(root.state.pending, Pending::ResolutionCasts { .. }) {
        act(&mut root, Action::FinishResolutionCasts);
    }
    settle(&mut root);
    assert_eq!(root.state.players[1].library[0], found);
    assert_eq!(root.state.players[1].cards_drawn_this_turn, 0);
}
