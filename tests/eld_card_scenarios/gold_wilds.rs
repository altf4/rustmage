//! The second half of green, including both inherited rules definitions.
use crate::gold_support::*;

#[test]
fn rider_spends_food_to_bind_a_blocker_to_its_exact_incarnation() {
    let mut g = scenario(P);
    let rider = field(&mut g, "Maraleaf Rider");
    let bear = field(&mut g, "Bear Cub");
    let blocker = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    reject(&mut g, activate(rider, 0));
    let meal = food(&mut g);
    act(&mut g, activate(rider, 0));
    aim(&mut g, Target::Card(blocker));
    offer(&mut g, meal);
    pay(&mut g);
    assert!(our_tokens(&g, "Food").is_empty());
    settle(&mut g);
    for stale in [false, true] {
        let mut child = g.clone();
        if stale {
            child.move_object(rider, Zone::Exile);
            child.move_object(rider, Zone::Battlefield);
            child.state.objects[rider as usize].summoning_sick = false;
        }
        attack(&mut child, &[rider, bear]);
        pass_pair(&mut child);
        let other = Action::Block {
            attacker: bear,
            blocker,
        };
        if stale {
            branch(&mut child, other);
        } else {
            reject(&mut child, Action::FinishBlockers);
            reject(&mut child, other);
            branch(
                &mut child,
                Action::Block {
                    attacker: rider,
                    blocker,
                },
            );
        }
    }
}

#[test]
fn adversary_looks_only_at_opposing_green_permanents_and_draws_on_a_player_hit() {
    for count in 0..=2 {
        let mut g = scenario(P);
        field(&mut g, "Grizzly Bears");
        put(&mut g, Q, "Forest", Zone::Battlefield);
        for _ in 0..count {
            put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        }
        let card = hand(&mut g, "Oakhame Adversary");
        act(&mut g, Action::AnnounceCast { card });
        let exact = if count > 0 { 1 } else { 3 };
        reject(
            &mut g,
            Action::PayCosts {
                payment: [0, 0, 0, 0, 1, exact - 1],
            },
        );
        payment(&mut g, [0, 0, 0, 0, 1, exact]);
        settle(&mut g);
        assert!(g.keywords(card).contains(Keywords::DEATHTOUCH));
        g.state.objects[card as usize].summoning_sick = false;
        attack(&mut g, &[card]);
        unblocked(&mut g);
        settle(&mut g);
        assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
        assert_eq!(g.state.players[1].life, 18);
    }
}

#[test]
fn once_and_future_keeps_target_roles_and_exiles_only_when_it_resolves() {
    let mut g = scenario(P);
    let a = put(&mut g, P, "Forest", Zone::Graveyard);
    let b = put(&mut g, P, "Shock", Zone::Graveyard);
    let alien = put(&mut g, Q, "Bear Cub", Zone::Graveyard);
    let card = hand(&mut g, "Once and Future");
    act(&mut g, Action::AnnounceCast { card });
    reject(&mut g, Action::FinishTargets);
    reject(&mut g, target(alien));
    act(&mut g, target(a));
    reject(&mut g, target(a));
    reject(&mut g, target(alien));
    let mut one = g.clone();
    act(&mut one, Action::FinishTargets);
    payment(&mut one, [0, 0, 0, 0, 1, 3]);
    settle(&mut one);
    assert_eq!(one.object_view(a).zone, Zone::Hand);
    assert_eq!(one.object_view(b).zone, Zone::Graveyard);
    assert_eq!(one.object_view(card).zone, Zone::Exile);
    aim(&mut g, Target::Card(b));
    for green in [2, 3] {
        for removed in 0..4 {
            let mut child = g.clone();
            payment(&mut child, [0, 0, 0, 0, green, 4 - green]);
            if removed & 1 != 0 {
                child.move_object(a, Zone::Exile);
            }
            if removed & 2 != 0 {
                child.move_object(b, Zone::Exile);
            }
            settle(&mut child);
            assert_eq!(
                child.object_view(a).zone,
                if removed & 1 == 0 {
                    Zone::Hand
                } else {
                    Zone::Exile
                }
            );
            assert_eq!(
                child.object_view(b).zone,
                if removed & 2 != 0 {
                    Zone::Exile
                } else if green >= 3 {
                    Zone::Hand
                } else {
                    Zone::Library
                }
            );
            assert_eq!(
                child.top_library_card(P) == Some(b),
                removed & 2 == 0 && green < 3
            );
            assert_eq!(
                child.object_view(card).zone,
                if removed == 3 {
                    Zone::Graveyard
                } else {
                    Zone::Exile
                }
            );
        }
    }
}

#[test]
fn once_upon_a_time_is_free_only_first_and_randomizes_only_the_unselected_five() {
    let mut g = scenario(P);
    let deep = put(&mut g, P, "Bear Cub", Zone::Library);
    let seen = [
        "Hill Giant",
        "Island",
        "Shock",
        "Grizzly Bears",
        "Prophetic Prism",
    ]
    .map(|name| put(&mut g, P, name, Zone::Library));
    let first = hand(&mut g, "Once Upon a Time");
    let second = hand(&mut g, "Once Upon a Time");
    let free = |card| Action::AnnounceFree {
        card,
        face: CastFace::Normal,
        flash_surcharge: false,
    };
    let mut paid = g.clone();
    act(&mut paid, Action::AnnounceCast { card: first });
    payment(&mut paid, [0, 0, 0, 0, 1, 1]);
    g.state.players[0].mana = [0; 6];
    reject(&mut g, Action::AnnounceCast { card: first });
    branch(&mut g, free(first));
    payment(&mut g, [0; 6]);
    reject(&mut g, free(second));
    pass_pair(&mut g);
    assert!(g.observe(Q).library_selection.is_none());
    let view = g.observe(P).library_selection.unwrap();
    assert_eq!((view.remaining.len(), view.candidates.len()), (5, 3));
    for wrong in [deep, seen[2], seen[4]] {
        reject(&mut g, Action::SelectLibrary { card: wrong });
    }
    for picked in [None, Some(seen[0]), Some(seen[1])] {
        let mut child = g.clone();
        if let Some(card) = picked {
            branch(&mut child, Action::SelectLibrary { card });
        }
        let before = child.state.rng;
        branch(&mut child, Action::FinishLibrarySelection);
        settle(&mut child);
        assert_ne!(child.state.rng, before);
        assert_eq!(child.top_library_card(P), Some(deep));
        let mut bottom = seen
            .into_iter()
            .filter(|&id| Some(id) != picked)
            .collect::<Vec<_>>();
        let mut actual = child.state.players[0].library[..bottom.len()].to_vec();
        actual.sort_unstable();
        bottom.sort_unstable();
        assert_eq!(actual, bottom);
        if let Some(card) = picked {
            assert_eq!(child.object_view(card).zone, Zone::Hand);
        }
        let other = child.observe(Q);
        for id in seen {
            assert_eq!(
                other.known_hand.contains(&child.object_ref(id)),
                Some(id) == picked
            );
        }
        finish_turn(&mut child);
        act(&mut child, Action::Pass);
        reject(&mut child, free(second));
    }
}

#[test]
fn outmuscle_places_the_counter_before_fighting_and_protects_before_lethal_damage_is_checked() {
    for green in [2, 3] {
        let mut g = scenario(P);
        let own = field(&mut g, "Bear Cub");
        let foe = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let card = hand(&mut g, "Outmuscle");
        act(&mut g, Action::AnnounceCast { card });
        reject(&mut g, target(foe));
        act(&mut g, target(own));
        reject(&mut g, target(own));
        aim(&mut g, Target::Card(foe));
        payment(&mut g, [0, 0, 0, 0, green, 4 - green]);
        let mut gone = g.clone();
        gone.move_object(foe, Zone::Exile);
        settle(&mut gone);
        assert_eq!(stats(&gone, own), (3, 3));
        assert_eq!(gone.object_view(own).damage, 0);
        settle(&mut g);
        assert_eq!(g.object_view(foe).zone, Zone::Graveyard);
        assert_eq!(g.on_battlefield(own), green == 3);
        if green == 3 {
            assert!(g.keywords(own).contains(Keywords::INDESTRUCTIBLE));
            assert_eq!(g.object_view(own).damage, 3);
            finish_turn(&mut g);
            assert_eq!(stats(&g, own), (3, 3));
            assert!(!g.keywords(own).contains(Keywords::INDESTRUCTIBLE));
        }
    }
}

#[test]
fn questing_beast_carries_other_attackers_through_prevention_and_hits_only_the_defenders_walker() {
    let mut g = scenario(P);
    let beast = summon(&mut g, "Questing Beast");
    assert!(
        g.keywords(beast).contains(
            Keywords::VIGILANCE
                .union(Keywords::HASTE)
                .union(Keywords::DEATHTOUCH)
        )
    );
    let bear = field(&mut g, "Bear Cub");
    let small = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let large = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let own = field(&mut g, "Oko, the Trickster");
    let enemy = put(&mut g, Q, "Oko, the Trickster", Zone::Battlefield);
    for walker in [own, enemy] {
        g.add_counter(walker, CounterKind::Loyalty, 6);
    }
    let fog = hand(&mut g, "Fog of War");
    cast(&mut g, fog, None);
    settle(&mut g);
    attack(&mut g, &[beast, bear]);
    assert!(!g.object_view(beast).tapped);
    pass_pair(&mut g);
    reject(
        &mut g,
        Action::Block {
            attacker: beast,
            blocker: small,
        },
    );
    let mut legal = g.clone();
    branch(
        &mut legal,
        Action::Block {
            attacker: beast,
            blocker: large,
        },
    );
    act(&mut g, Action::FinishBlockers);
    pass_pair(&mut g);
    assert_eq!(g.state.players[1].life, 14);
    reject(&mut g, target(own));
    reject(&mut g, target(small));
    aim(&mut g, Target::Card(enemy));
    settle(&mut g);
    assert_eq!(g.counter_count(enemy, CounterKind::Loyalty), 2);
    assert_eq!(g.counter_count(own, CounterKind::Loyalty), 6);
}

#[test]
fn wildspeaker_ignores_humans_and_opposing_creatures_in_both_modes() {
    let mut g = scenario(P);
    let human = field(&mut g, "Garenbrig Squire");
    g.add_counter(human, CounterKind::PlusOne, 5);
    let enemy = put(&mut g, Q, "Shivan Dragon", Zone::Battlefield);
    let card = hand(&mut g, "Return of the Wildspeaker");
    let mut empty = g.clone();
    act(&mut empty, Action::AnnounceCast { card });
    act(&mut empty, Action::ChooseMode { mode: 0 });
    pay(&mut empty);
    settle(&mut empty);
    assert_eq!(empty.state.players[0].cards_drawn_this_turn, 0);
    let giant = field(&mut g, "Hill Giant");
    let bear = field(&mut g, "Bear Cub");
    act(&mut g, Action::AnnounceCast { card });
    for mode in [0, 1] {
        let mut child = g.clone();
        branch(&mut child, Action::ChooseMode { mode });
        payment(&mut child, [0, 0, 0, 0, 1, 4]);
        settle(&mut child);
        assert_eq!(
            child.state.players[0].cards_drawn_this_turn,
            if mode == 0 { 3 } else { 0 }
        );
        assert_eq!(stats(&child, human), (7, 7));
        assert_eq!(stats(&child, enemy), (5, 5));
        assert_eq!(
            stats(&child, giant),
            if mode == 1 { (6, 6) } else { (3, 3) }
        );
        assert_eq!(stats(&child, bear), if mode == 1 { (5, 5) } else { (2, 2) });
        finish_turn(&mut child);
        assert_eq!(stats(&child, bear), (2, 2));
    }
}

#[test]
fn return_to_nature_reprint_keeps_modes_and_zones_distinct() {
    let mut g = scenario(P);
    let artifact = field(&mut g, "Swiftfoot Boots");
    let enchantment = put(&mut g, Q, "Phyrexian Arena", Zone::Battlefield);
    let own = put(&mut g, P, "Shock", Zone::Graveyard);
    let foe = put(&mut g, Q, "Forest", Zone::Graveyard);
    let card = hand(&mut g, "Return to Nature");
    act(&mut g, Action::AnnounceCast { card });
    for (mode, id, wrong) in [
        (0, artifact, enchantment),
        (1, enchantment, artifact),
        (2, own, artifact),
        (2, foe, enchantment),
    ] {
        let mut child = g.clone();
        branch(&mut child, Action::ChooseMode { mode });
        reject(&mut child, target(wrong));
        aim(&mut child, Target::Card(id));
        payment(&mut child, [0, 0, 0, 0, 1, 1]);
        settle(&mut child);
        assert_eq!(
            child.object_view(id).zone,
            if mode == 2 {
                Zone::Exile
            } else {
                Zone::Graveyard
            }
        );
    }
}

#[test]
fn both_faces_of_acolyte_make_one_chosen_color_and_the_creature_must_be_ready_to_tap() {
    let mut g = scenario(P);
    let card = venture(&mut g, "Rosethorn Acolyte // Seasonal Ritual", None, GREEN);
    pass_pair(&mut g);
    let colorless = [0, 0, 0, 0, 0, 1];
    reject(
        &mut g,
        Action::ChooseMana {
            production: colorless,
        },
    );
    for i in 0..5 {
        let mut child = g.clone();
        let mut production = [0; 6];
        production[i] = 1;
        let before = child.state.players[0].mana;
        branch(&mut child, Action::ChooseMana { production });
        settle(&mut child);
        assert_eq!(child.state.players[0].mana[i], before[i] + 1);
        replay(&mut child, card, [0, 0, 0, 0, 1, 2]);
        assert_eq!(stats(&child, card), (2, 3));
        reject(&mut child, mana(card, 0, production));
        child.state.objects[card as usize].summoning_sick = false;
        child.state.players[0].mana = [0; 6];
        reject(&mut child, mana(card, 0, colorless));
        branch(&mut child, mana(card, 0, production));
        assert_eq!(child.state.players[0].mana, production);
        assert!(child.object_view(card).tapped);
    }
}

#[test]
fn halberds_entry_restriction_does_not_carry_over_to_its_equip_ability() {
    let mut g = scenario(P);
    let human = field(&mut g, "Garenbrig Squire");
    let bear = field(&mut g, "Bear Cub");
    let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let card = paid(&mut g, "Rosethorn Halberd", GREEN);
    pass_pair(&mut g);
    for wrong in [human, enemy] {
        reject(&mut g, target(wrong));
    }
    aim(&mut g, Target::Card(bear));
    settle(&mut g);
    assert_eq!(stats(&g, bear), (4, 3));
    let mut off_phase = g.clone();
    off_phase.state.step = Step::End;
    reject(&mut off_phase, activate(card, 0));
    act(&mut g, activate(card, 0));
    reject(&mut g, target(enemy));
    aim(&mut g, Target::Card(human));
    reject(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 0, 0, 0, 4],
        },
    );
    payment(&mut g, [0, 0, 0, 0, 0, 5]);
    settle(&mut g);
    assert_eq!(stats(&g, bear), (2, 2));
    assert_eq!(stats(&g, human), (4, 3));
}

#[test]
fn spider_and_enchanted_bear_each_block_a_flyer_but_only_the_aura_supplies_giant() {
    let mut g = scenario(P);
    let spider = summon(&mut g, "Sporecap Spider");
    assert_eq!(stats(&g, spider), (1, 5));
    let bear = field(&mut g, "Bear Cub");
    let card = hand(&mut g, "Tall as a Beanstalk");
    cast(&mut g, card, Some(Target::Card(bear)));
    settle(&mut g);
    let body = g.object_view(bear);
    assert!(body.has_subtype("Bear") && body.has_subtype("Giant"));
    assert_eq!(stats(&g, bear), (5, 5));
    let attacker = put(&mut g, Q, "Shivan Dragon", Zone::Battlefield);
    g.state.active = Q;
    g.state.priority = Q;
    attack(&mut g, &[attacker]);
    pass_pair(&mut g);
    for blocker in [spider, bear] {
        assert!(g.keywords(blocker).contains(Keywords::REACH));
        branch(&mut g.clone(), Action::Block { attacker, blocker });
    }
    g.move_object(card, Zone::Graveyard);
    assert!(!g.object_view(bear).has_subtype("Giant"));
    assert_eq!(stats(&g, bear), (2, 2));
    reject(
        &mut g,
        Action::Block {
            attacker,
            blocker: bear,
        },
    );
    branch(
        &mut g,
        Action::Block {
            attacker,
            blocker: spider,
        },
    );
}

#[test]
fn faren_checks_the_attacking_ally_and_uses_current_or_departed_power() {
    let mut g = scenario(P);
    let knight = field(&mut g, "Syr Faren, the Hengehammer");
    let bear = field(&mut g, "Bear Cub");
    let idle = field(&mut g, "Bear Cub");
    attack(&mut g, &[knight, bear]);
    reject(&mut g, target(knight));
    reject(&mut g, target(idle));
    aim(&mut g, Target::Card(bear));
    let growth = hand(&mut g, "Giant Growth");
    cast(&mut g, growth, Some(Target::Card(knight)));
    pass_pair(&mut g);
    for gone in [false, true] {
        let mut child = g.clone();
        if gone {
            child.move_object(knight, Zone::Graveyard);
        }
        settle(&mut child);
        assert_eq!(stats(&child, bear), (7, 7));
        assert_eq!(stats(&child, idle), (2, 2));
        finish_turn(&mut child);
        assert_eq!(stats(&child, bear), (2, 2));
    }
}

#[test]
fn trail_triggers_per_food_and_looks_privately_after_payment() {
    let mut g = scenario(P);
    summon(&mut g, "Trail of Crumbs");
    let [meal] = our_tokens(&g, "Food")[..] else {
        panic!("expected one Food")
    };
    let other = food(&mut g);
    let [below, permanent, instant] =
        ["Forest", "Bear Cub", "Shock"].map(|name| put(&mut g, P, name, Zone::Library));
    let spell = hand(&mut g, "Giant Opportunity");
    cast(&mut g, spell, None);
    pass_pair(&mut g);
    sacrifice(&mut g, meal);
    sacrifice(&mut g, other);
    order(&mut g);
    assert_eq!(g.state.stack.len(), 2);
    pass_pair(&mut g);
    act(&mut g, Action::DeclineResolutionMana);
    assert_eq!(g.top_library_card(P), Some(instant));
    pass_pair(&mut g);
    branch(
        &mut g,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 1],
        },
    );
    let view = g.observe(P).library_selection.unwrap();
    assert_eq!((view.remaining.len(), view.candidates.len()), (2, 1));
    assert!(g.observe(Q).library_selection.is_none());
    reject(&mut g, Action::SelectLibrary { card: below });
    reject(&mut g, Action::SelectLibrary { card: instant });
    let mut none = g.clone();
    act(&mut none, Action::FinishLibrarySelection);
    for card in [permanent, instant] {
        branch(&mut none, Action::OrderLibraryBottom { card });
    }
    settle(&mut none);
    assert_eq!(&none.state.players[0].library[..2], &[instant, permanent]);
    branch(&mut g, Action::SelectLibrary { card: permanent });
    act(&mut g, Action::FinishLibrarySelection);
    if g.legal_actions()
        .contains(&Action::OrderLibraryBottom { card: instant })
    {
        act(&mut g, Action::OrderLibraryBottom { card: instant });
    }
    settle(&mut g);
    assert_eq!(g.object_view(permanent).zone, Zone::Hand);
    assert_eq!(g.top_library_card(P), Some(below));
    assert!(g.observe(Q).known_hand.contains(&g.object_ref(permanent)));
    assert!(!g.observe(Q).known_hand.contains(&g.object_ref(instant)));
    assert_eq!(g.state.players[0].library[0], instant);
}

#[test]
fn oaken_boon_counters_persist_after_casting_the_treefolk_and_through_cleanup() {
    let mut g = scenario(P);
    let bear = field(&mut g, "Bear Cub");
    let card = venture(
        &mut g,
        "Tuinvale Treefolk // Oaken Boon",
        Some(Target::Card(bear)),
        [0, 0, 0, 0, 1, 3],
    );
    settle(&mut g);
    assert_eq!(g.counter_count(bear, CounterKind::PlusOne), 2);
    replay(&mut g, card, [0, 0, 0, 0, 1, 5]);
    assert_eq!(stats(&g, card), (6, 5));
    finish_turn(&mut g);
    assert_eq!(stats(&g, bear), (4, 4));
}

#[test]
fn wicked_wolf_can_skip_its_fight_or_eat_food_before_damage() {
    let mut g = scenario(P);
    let meal = food(&mut g);
    let ally = field(&mut g, "Bear Cub");
    let foe = put(&mut g, Q, "Fierce Witchstalker", Zone::Battlefield);
    let wolf = paid(&mut g, "Wicked Wolf", [0, 0, 0, 0, 2, 2]);
    pass_pair(&mut g);
    reject(&mut g, target(ally));
    let mut decline = g.clone();
    branch(&mut decline, Action::FinishTargets);
    settle(&mut decline);
    assert_eq!(decline.object_view(foe).damage, 0);
    aim(&mut g, Target::Card(foe));
    act(&mut g, activate(wolf, 0));
    offer(&mut g, meal);
    pay(&mut g);
    pass_pair(&mut g);
    assert!(g.object_view(wolf).tapped);
    assert!(g.keywords(wolf).contains(Keywords::INDESTRUCTIBLE));
    assert_eq!(stats(&g, wolf), (4, 4));
    settle(&mut g);
    assert_eq!(g.object_view(foe).zone, Zone::Graveyard);
    assert_eq!(g.object_view(wolf).damage, 4);
    finish_turn(&mut g);
    assert!(!g.keywords(wolf).contains(Keywords::INDESTRUCTIBLE));
    assert_eq!(stats(&g, wolf), (4, 4));
}

#[test]
fn preserver_reprint_delays_its_counters_until_the_paid_reflexive_trigger() {
    let mut g = scenario(P);
    g.state.step = Step::End;
    let elf = summon(&mut g, "Wildborn Preserver");
    assert!(
        g.keywords(elf)
            .contains(Keywords::FLASH.union(Keywords::REACH))
    );
    g.state.step = Step::Main1;
    summon(&mut g, "Garenbrig Squire");
    let bear = hand(&mut g, "Bear Cub");
    cast(&mut g, bear, None);
    pass_pair(&mut g);
    pass_pair(&mut g);
    let mut decline = g.clone();
    branch(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(stats(&decline, elf), (2, 2));
    branch(&mut g, Action::ChooseOptional { accept: true });
    act(&mut g, Action::ChooseX { value: 3 });
    choose(&mut g, |a| matches!(a, Action::PayResolutionMana { .. }));
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(stats(&g, elf), (2, 2));
    settle(&mut g);
    assert_eq!(stats(&g, elf), (5, 5));
}

#[test]
fn tracker_requires_another_nonhuman_on_declaration_and_resolution_in_both_roles() {
    for attacker in [false, true] {
        for present in [false, true] {
            let mut g = scenario(if attacker { P } else { Q });
            let tracker = field(&mut g, "Wildwood Tracker");
            field(&mut g, "Garenbrig Squire");
            let bear = present.then(|| field(&mut g, "Bear Cub"));
            if attacker {
                attack(&mut g, &[tracker]);
            } else {
                let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
                attack(&mut g, &[enemy]);
                pass_pair(&mut g);
                act(
                    &mut g,
                    Action::Block {
                        attacker: enemy,
                        blocker: tracker,
                    },
                );
                act(&mut g, Action::FinishBlockers);
            }
            assert_eq!(g.state.stack.len(), usize::from(present));
            if let Some(bear) = bear {
                let mut stale = g.clone();
                stale.move_object(bear, Zone::Hand);
                settle(&mut stale);
                assert_eq!(stats(&stale, tracker), (1, 1));
            }
            settle(&mut g);
            assert_eq!(stats(&g, tracker), if present { (2, 2) } else { (1, 1) });
            finish_turn(&mut g);
            assert_eq!(stats(&g, tracker), (1, 1));
        }
    }
}

#[test]
fn quarry_boars_feed_their_controller_on_death_only() {
    let mut g = scenario(P);
    paid(&mut g, "Wolf's Quarry", [0, 0, 0, 0, 2, 4]);
    settle(&mut g);
    let boars = our_tokens(&g, "Boar");
    assert_eq!(boars.len(), 3);
    for &boar in &boars {
        assert_eq!(stats(&g, boar), (1, 1));
        assert_eq!(g.object_view(boar).colors, 16);
    }
    g.move_object(boars[0], Zone::Exile);
    for (i, &boar) in boars[1..].iter().enumerate() {
        let shock = hand(&mut g, "Shock");
        cast(&mut g, shock, Some(Target::Card(boar)));
        settle(&mut g);
        assert_eq!(our_tokens(&g, "Food").len(), i + 1);
    }
}

#[test]
fn yorvo_compares_the_new_creature_to_its_updated_power() {
    let mut g = scenario(P);
    let yorvo = summon(&mut g, "Yorvo, Lord of Garenbrig");
    assert_eq!(g.counter_count(yorvo, CounterKind::PlusOne), 4);
    for (name, expected) in [
        ("Lovestruck Beast // Heart's Desire", 5),
        ("Colossal Dreadmaw", 6),
        ("Maraleaf Pixie", 5),
        ("Hill Giant", 4),
    ] {
        let mut child = g.clone();
        let entrant = hand(&mut child, name);
        cast(&mut child, entrant, None);
        pass_pair(&mut child);
        if name == "Colossal Dreadmaw" {
            child.move_object(entrant, Zone::Exile);
        }
        settle(&mut child);
        assert_eq!(child.counter_count(yorvo, CounterKind::PlusOne), expected);
    }
}
