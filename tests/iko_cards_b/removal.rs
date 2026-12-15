use crate::flows::{
    announce_activation, apply_raw_and_index, checkpoint, choose_targets, resolve, tokens,
};
use crate::{cast_named, cycling::cycle, next_turn, passes, play, support::*};
use rustmage_core::{cards::*, engine::*};

#[test]
fn blitz_leech_flashes_in_removes_a_mixed_inventory_then_leaves_only_a_temporary_penalty() {
    let p = Player::P0;
    let mut g = scenario(p.other());
    let ally = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Gloom Pangolin", Zone::Battlefield);
    for kind in [
        CounterKind::Flying,
        CounterKind::PlusOne,
        CounterKind::Foreshadow,
    ] {
        g.add_counter(enemy, kind, 2);
    }
    act(&mut g, Action::Pass);
    let leech = cast_named(&mut g, "Blitz Leech", None);
    checkpoint(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    assert_eq!(stats(&g, leech), (5, 2));
    assert!(g.keywords(leech).contains(Keywords::FLASH));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(ally),
        },
    );
    choose_targets(&mut g, &[Target::Card(enemy)]);
    resolve(&mut g);
    assert!(g.object_view(enemy).counters.is_empty());
    assert!(!g.keywords(enemy).contains(Keywords::FLYING));
    assert_eq!(stats(&g, enemy), (-1, 3));
    next_turn(&mut g);
    assert_eq!(stats(&g, enemy), (1, 5));
    assert!(g.object_view(enemy).counters.is_empty());
}

#[test]
fn blood_curdle_requires_a_surviving_friendly_choice_unless_the_spell_loses_its_target() {
    let p = Player::P1;
    let mut g = scenario(p);
    let recipient = put(&mut g, p, "Gloom Pangolin", Zone::Battlefield);
    g.state.objects[recipient as usize].gained_keywords = Keywords::PROTECTION_BLACK;
    let victim = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Frenzied Raptor", Zone::Battlefield);
    let spell = put(&mut g, p, "Blood Curdle", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(recipient),
        },
    );
    choose_targets(&mut g, &[Target::Card(victim)]);
    pay(&mut g);
    let mut stale = g.clone();
    stale.move_object(victim, Zone::Exile);
    resolve(&mut stale);
    assert!(stale.object_view(recipient).counters.is_empty());
    for survives in [false, true] {
        let mut child = g.clone();
        if survives {
            child.state.objects[victim as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
        }
        passes(&mut child);
        assert_eq!(
            child.object_view(victim).zone,
            if survives {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
        reject(&mut child, Action::FinishEffectChoice);
        let object = child.object_ref(enemy);
        reject(&mut child, Action::ChooseEffectObject { object });
        let object = child.object_ref(recipient);
        apply_raw_and_index(&mut child, Action::ChooseEffectObject { object });
        settle(&mut child);
        assert_eq!(child.counter_count(recipient, CounterKind::Menace), 1);
    }
}

#[test]
fn hunted_nightmare_targets_the_player_then_that_player_places_the_counter() {
    let p = Player::P0;
    let mut g = scenario(p);
    let other = p.other();
    let mut empty = g.clone();
    let nightmare = cast_named(&mut empty, "Hunted Nightmare", None);
    checkpoint(
        &mut empty,
        Action::ChooseTarget {
            target: Target::Player(other),
        },
    );
    choose_targets(&mut empty, &[Target::Player(other)]);
    resolve(&mut empty);
    assert_eq!(stats(&empty, nightmare), (4, 5));
    assert!(empty.keywords(nightmare).contains(Keywords::MENACE));

    let chosen = put(&mut g, other, "Grizzly Bears", Zone::Battlefield);
    let unchosen = put(&mut g, other, "Dr. Joseph M'Benga", Zone::Battlefield);
    g.add_counter(chosen, CounterKind::Hexproof, 1);
    let source = cast_named(&mut g, "Hunted Nightmare", None);
    let mut protected = g.clone();
    act(&mut protected, Action::Pass);
    play(&mut protected, "Surge of Salvation", None);
    assert_eq!(protected.counter_count(chosen, CounterKind::Deathtouch), 0);
    assert_eq!(
        protected.counter_count(unchosen, CounterKind::Deathtouch),
        0
    );
    checkpoint(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(other),
        },
    );
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p),
        },
    );
    choose_targets(&mut g, &[Target::Player(other)]);
    passes(&mut g);
    assert_eq!(g.actor(), Some(other));
    let object = g.object_ref(source);
    reject(&mut g, Action::ChooseEffectObject { object });
    let object = g.object_ref(chosen);
    apply_raw_and_index(&mut g, Action::ChooseEffectObject { object });
    settle(&mut g);
    assert_eq!(g.counter_count(chosen, CounterKind::Deathtouch), 2);
    assert_eq!(g.counter_count(unchosen, CounterKind::Deathtouch), 0);
    assert!(
        g.observe(p)
            .counter_placement_history
            .iter()
            .any(|r| r.object == object && r.placed_by == other)
    );
}

#[test]
fn mentors_target_nonhumans_then_count_all_current_keyword_bearers_at_resolution() {
    let p = Player::P0;
    for (name, printed, kind, keyword, size, price) in [
        (
            "Duskfang Mentor",
            "Healer's Hawk",
            CounterKind::Lifelink,
            Keywords::LIFELINK,
            (1, 3),
            [0, 0, 1, 0, 0, 1],
        ),
        (
            "Frillscare Mentor",
            "Cavern Whisperer",
            CounterKind::Menace,
            Keywords::MENACE,
            (3, 2),
            [0, 0, 0, 1, 0, 2],
        ),
    ] {
        let mut g = scenario(p);
        let pupil = put(&mut g, p, "Gloom Pangolin", Zone::Battlefield);
        let human = put(&mut g, p, "Whisper Squad", Zone::Battlefield);
        let changeling = put(&mut g, p, "Changeling Wayfinder", Zone::Battlefield);
        let natural = put(&mut g, p, printed, Zone::Battlefield);
        let enemy = put(&mut g, p.other(), printed, Zone::Battlefield);
        let mentor = cast_named(&mut g, name, None);
        checkpoint(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(pupil),
            },
        );
        for invalid in [human, mentor, changeling, enemy] {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(invalid),
                },
            );
        }
        choose_targets(&mut g, &[Target::Card(pupil)]);
        resolve(&mut g);
        assert_eq!(stats(&g, mentor), size);
        assert_eq!(g.counter_count(pupil, kind), 1);
        assert!(g.keywords(pupil).contains(keyword));
        reject(
            &mut g,
            Action::AnnounceActivate {
                card: mentor,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        next_turn(&mut g);
        next_turn(&mut g);
        g.state.players[0].mana = price;
        announce_activation(&mut g, mentor, 0);
        pay(&mut g);
        assert!(g.object_view(mentor).tapped);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        g.add_counter(human, kind, 1);
        let mut lost = g.clone();
        lost.pay_counters(pupil, &Counters::of(kind, 1));
        settle(&mut lost);
        assert_eq!(lost.counter_count(pupil, CounterKind::PlusOne), 0);
        settle(&mut g);
        for id in [pupil, human, natural] {
            assert_eq!(g.counter_count(id, CounterKind::PlusOne), 1, "{name}");
        }
        for id in [mentor, changeling, enemy] {
            assert_eq!(g.counter_count(id, CounterKind::PlusOne), 0, "{name}");
        }
    }
}

#[test]
fn extinction_event_exiles_the_chosen_parity_across_both_seats_including_zero() {
    let p = Player::P0;
    let mut g = scenario(p);
    let odd = put(&mut g, p, "Serrated Scorpion", Zone::Battlefield);
    let even = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    g.state.objects[even as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
    let bastion = play(&mut g, "Bastion of Remembrance", None);
    let token = Card::from_catalogue_id(5241);
    assert_eq!(tokens(&g, p, token).len(), 1);
    cast_named(&mut g, "Extinction Event", None);
    reject(
        &mut g,
        Action::ChooseManaValueParity {
            parity: ManaValueParity::Odd,
        },
    );
    passes(&mut g);
    for parity in [ManaValueParity::Odd, ManaValueParity::Even] {
        let mut child = g.clone();
        apply_raw_and_index(&mut child, Action::ChooseManaValueParity { parity });
        settle(&mut child);
        let remove_odd = parity == ManaValueParity::Odd;
        assert_eq!(
            child.object_view(odd).zone,
            if remove_odd {
                Zone::Exile
            } else {
                Zone::Battlefield
            }
        );
        assert_eq!(
            child.object_view(even).zone,
            if remove_odd {
                Zone::Battlefield
            } else {
                Zone::Exile
            }
        );
        assert_eq!(tokens(&child, p, token).len(), usize::from(remove_odd));
        assert_eq!(child.object_view(bastion).zone, Zone::Battlefield);
        assert_eq!(
            (child.state.players[0].life, child.state.players[1].life),
            (20, 20)
        );
    }
}

#[test]
fn deadeye_requires_actual_damage_to_this_incarnation_this_turn_on_either_side() {
    let p = Player::P1;
    let mut g = scenario(p.other());
    let own = put(&mut g, p, "Gloom Pangolin", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Gloom Pangolin", Zone::Battlefield);
    let protected = put(&mut g, p, "Gloom Pangolin", Zone::Battlefield);
    g.state.objects[protected as usize].gained_keywords = Keywords::PROTECTION_RED;
    play(&mut g, "Pyroclasm", None);
    assert_eq!(g.object_view(protected).damage, 0);
    let mut late = g.clone();
    next_turn(&mut late);
    late.state.players[1].mana = [0, 0, 1, 0, 0, 3];
    play(&mut late, "Lurking Deadeye", None);
    for saved in [own, enemy] {
        assert_eq!(late.object_view(saved).zone, Zone::Battlefield);
    }
    act(&mut g, Action::Pass);
    let deadeye = cast_named(&mut g, "Lurking Deadeye", None);
    checkpoint(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(own),
        },
    );
    assert_eq!(stats(&g, deadeye), (4, 2));
    assert!(g.keywords(deadeye).contains(Keywords::FLASH));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(protected),
        },
    );
    for victim in [own, enemy] {
        let mut child = g.clone();
        choose_targets(&mut child, &[Target::Card(victim)]);
        let mut stale = child.clone();
        stale.move_object(victim, Zone::Exile);
        stale.move_object(victim, Zone::Battlefield);
        resolve(&mut stale);
        assert_eq!(stale.object_view(victim).zone, Zone::Battlefield);
        resolve(&mut child);
        assert_eq!(child.object_view(victim).zone, Zone::Graveyard);
    }
}

#[test]
fn mutual_destruction_may_sacrifice_its_sole_flash_provider_or_its_own_target() {
    let p = Player::P1;
    let mut g = scenario(p.other());
    let enemy = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let spare = put(&mut g, p, "Frenzied Raptor", Zone::Battlefield);
    let card = put(&mut g, p, "Mutual Destruction", Zone::Hand);
    act(&mut g, Action::Pass);
    let announce = Action::AnnounceCast { card };
    reject(&mut g, announce.clone());
    let provider = put(&mut g, p, "Spectral Sailor", Zone::Battlefield);
    g.state.players[1].mana = [0, 0, 1, 0, 0, 0];
    act(&mut g, announce);
    for (target, payment) in [(enemy, provider), (enemy, spare), (spare, spare)] {
        let mut branch = g.clone();
        choose_targets(&mut branch, &[Target::Card(target)]);
        let bad = branch.object_ref(enemy);
        reject(&mut branch, Action::ChooseAdditionalCost { object: bad });
        let object = branch.object_ref(payment);
        act(&mut branch, Action::ChooseAdditionalCost { object });
        pay(&mut branch);
        assert_eq!(
            branch.keywords(card).contains(Keywords::FLASH),
            payment != provider
        );
        assert_eq!(branch.object_view(payment).zone, Zone::Graveyard);
        assert_eq!(branch.state.players[1].mana, [0; 6]);
        settle(&mut branch);
        assert_eq!(branch.object_view(target).zone, Zone::Graveyard);
        assert_eq!(
            branch.object_view(enemy).zone,
            if target == enemy {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
    }

    let mut main = scenario(p);
    let victim = put(&mut main, p.other(), "Grizzly Bears", Zone::Battlefield);
    let card = put(&mut main, p, "Mutual Destruction", Zone::Hand);
    reject(&mut main, Action::AnnounceCast { card });
    let own = put(&mut main, p, "Frenzied Raptor", Zone::Battlefield);
    act(&mut main, Action::AnnounceCast { card });
    choose_targets(&mut main, &[Target::Card(victim)]);
    let object = main.object_ref(own);
    act(&mut main, Action::ChooseAdditionalCost { object });
    pay(&mut main);
    settle(&mut main);
    assert_eq!(main.object_view(victim).zone, Zone::Graveyard);
}

#[test]
fn nethroi_allows_nonland_targets_but_only_both_spent_colors_destroy_a_noncreature() {
    let p = Player::P0;
    for (mana, enhanced) in [
        ([0, 0, 1, 0, 0, 2], false),
        ([1, 0, 1, 0, 0, 1], false),
        ([0, 0, 1, 0, 1, 1], false),
        ([1, 0, 1, 0, 1, 0], true),
    ] {
        let mut root = scenario(p);
        let artifact = put(&mut root, p.other(), "Swiftfoot Boots", Zone::Battlefield);
        let creature = put(&mut root, p, "Grizzly Bears", Zone::Battlefield);
        let land = put(
            &mut root,
            p.other(),
            "Scene of the Crime",
            Zone::Battlefield,
        );
        root.create_tokens(p, Card::from_catalogue_id(5241), 1, false);
        let token = tokens(&root, p, Card::from_catalogue_id(5241))[0];
        let card = put(&mut root, p, "Mythos of Nethroi", Zone::Hand);
        root.state.players[0].mana = mana;
        act(&mut root, Action::AnnounceCast { card });
        reject(
            &mut root,
            Action::ChooseTarget {
                target: Target::Card(land),
            },
        );
        for target in [artifact, creature, token] {
            let mut g = root.clone();
            choose_targets(&mut g, &[Target::Card(target)]);
            pay(&mut g);
            assert_eq!(g.state.players[0].mana, [0; 6]);
            settle(&mut g);
            assert_eq!(
                g.object_view(target).zone == Zone::Battlefield,
                target == artifact && !enhanced
            );
        }
    }
}

#[test]
fn nethroi_checks_live_creature_status_but_a_copy_has_no_color_receipts() {
    let p = Player::P0;
    let mut g = scenario(p);
    let reflection = put(&mut g, p, "Reptilian Reflection", Zone::Battlefield);
    let cycler = put(&mut g, p, "Lava Serpent", Zone::Hand);
    g.state.players[0].mana = [0, 0, 1, 0, 0, 4];
    cast_named(&mut g, "Mythos of Nethroi", Some(Target::Card(reflection)));
    cycle(&mut g, cycler);
    let choice = Action::ChooseOptional { accept: true };
    checkpoint(&mut g, choice.clone());
    act(&mut g, choice);
    assert!(g.is_creature(reflection));
    resolve(&mut g);
    assert_eq!(g.object_view(reflection).zone, Zone::Graveyard);

    let mut g = scenario(p);
    put(&mut g, p, "Double Vision", Zone::Battlefield);
    let original = put(&mut g, p.other(), "Swiftfoot Boots", Zone::Battlefield);
    let alternate = put(&mut g, p.other(), "Doubling Season", Zone::Battlefield);
    g.state.players[0].mana = [1, 0, 1, 0, 1, 0];
    cast_named(&mut g, "Mythos of Nethroi", Some(Target::Card(original)));
    passes(&mut g);
    assert!(g.observe(p).retarget.unwrap().item.is_copy);
    act(
        &mut g,
        Action::SetStackTarget {
            index: 0,
            target: Target::Card(alternate),
        },
    );
    act(&mut g, Action::FinishStackTargets);
    settle(&mut g);
    assert_eq!(g.object_view(original).zone, Zone::Graveyard);
    assert_eq!(g.object_view(alternate).zone, Zone::Battlefield);
}
