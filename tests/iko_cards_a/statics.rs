use super::*;

fn entry_mode(index: u16) -> Action {
    Action::ChooseEntryValue {
        value: EntryChoiceValue::NamedMode(index),
    }
}

#[test]
fn magistrate_follows_control_and_only_restricts_casting_from_outside_hand() {
    let p = Player::P1;
    let mut g = scenario(p);
    let ban = field(&mut g, p.other(), "Drannith Magistrate");
    let spell = put(&mut g, p, "Bear Cub", Zone::Exile);
    let land = put(&mut g, p, "Island", Zone::Exile);
    for card in [land, spell] {
        g.grant_exile_play_permission(p, g.object_ref(card), false);
    }
    let flashback = put(&mut g, p, "Think Twice", Zone::Graveyard);
    let top = put(&mut g, p, "Bear Cub", Zone::Library);
    g.state.players[p.index()].library_top_play = true;
    let actions = [
        Action::AnnounceExile { card: spell },
        Action::AnnounceCast { card: top },
        Action::AnnounceFlashback { card: flashback },
    ];
    let mut controlled = g.clone();
    controlled.record_control(controlled.object_ref(ban), p, None);
    let mut blanked = g.clone();
    let subdual = hand(&mut blanked, p, "Mystic Subdual");
    cast(&mut blanked, subdual, Some(Target::Card(ban)));
    settle(&mut blanked);
    for action in actions {
        reject(&mut g, action.clone());
        assert!(controlled.legal_actions().contains(&action));
        assert!(blanked.legal_actions().contains(&action));
    }
    act(&mut g, Action::PlayLand { card: land });
    act(&mut g, Action::TapMana { card: land });
    let creature = hand(&mut g, p, "Maned Serval");
    cast(&mut g, creature, None);
    settle(&mut g);
    assert!(g.on_battlefield(creature));
    let cycling = hand(&mut g, p, "Drannith Healer");
    act(&mut g, activate(cycling));
    pay(&mut g);
    assert_eq!(g.object_view(cycling).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(top).zone, Zone::Hand);
    act(
        &mut controlled,
        Action::AnnounceFlashback { card: flashback },
    );
    pay(&mut controlled);
    settle(&mut controlled);
    assert_eq!(controlled.object_view(flashback).zone, Zone::Exile);
}

#[test]
fn magistrate_limits_a_free_resolution_offer_without_exposing_the_opponents_hand() {
    let p = Player::P0;
    let mut g = scenario(p);
    let kaya = put(&mut g, p, "Kaya the Inexorable", Zone::Hand);
    cast(&mut g, kaya, None);
    settle(&mut g);
    g.add_counter(kaya, CounterKind::Loyalty, 2);
    act(
        &mut g,
        Action::AnnounceActivate {
            card: kaya,
            ability: 2,
            counter_payment: Counters::default(),
        },
    );
    complete(&mut g);
    settle(&mut g);
    let ban = field(&mut g, p.other(), "Drannith Magistrate");
    let [hidden, exiled, dead] = [Zone::Hand, Zone::Exile, Zone::Graveyard]
        .map(|zone| put(&mut g, p, "Toski, Bearer of Secrets", zone));
    g.state.players[p.index()].mana = [0; 6];
    g.begin_step(Step::Upkeep);
    g.prepare_triggers();
    let mut open = g.clone();
    open.move_object(ban, Zone::Graveyard);
    pass_pair(&mut g);
    pass_pair(&mut open);
    let opponent = g.observe(p.other());
    assert!(opponent.resolution_free_casts.is_none());
    assert!(opponent.objects.iter().all(|row| row.id != hidden));
    for card in [dead, exiled] {
        let action = Action::CastExiledDuringResolution {
            object: g.object_ref(card),
            face: CastFace::Normal,
        };
        assert!(open.legal_actions().contains(&action));
        reject(&mut g, action);
    }
    let object = g.object_ref(hidden);
    act(
        &mut g,
        Action::CastFreeDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    complete(&mut g);
    act(&mut g, Action::FinishResolutionCasts);
    settle(&mut g);
    assert!(g.on_battlefield(hidden));
}

#[test]
fn glider_and_pteron_choose_one_entry_counter_before_doubling_and_rechoose_on_blink() {
    let p = Player::P0;
    for (name, cost, second, ability, body) in [
        (
            "Helica Glider",
            [1, 0, 0, 0, 0, 2],
            CounterKind::FirstStrike,
            Keywords::FIRST_STRIKE,
            (2, 2),
        ),
        (
            "Wingfold Pteron",
            [0, 1, 0, 0, 0, 5],
            CounterKind::Hexproof,
            Keywords::HEXPROOF,
            (3, 6),
        ),
    ] {
        let mut g = scenario(p);
        put(&mut g, p, "Doubling Season", Zone::Battlefield);
        let id = hand(&mut g, p, name);
        g.state.players[p.index()].mana = cost;
        cast(&mut g, id, None);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        pass_pair(&mut g);
        assert_eq!(g.actor(), Some(p));
        reject(&mut g, entry_mode(2));
        for index in [0, 1] {
            let mut chosen = branch(g.clone(), entry_mode(index));
            settle(&mut chosen);
            let (counter, keyword) = if index == 0 {
                (CounterKind::Flying, Keywords::FLYING)
            } else {
                (second, ability)
            };
            assert_eq!(chosen.object_view(id).counters, Counters::of(counter, 2));
            assert!(chosen.keywords(id).contains(keyword));
            assert_eq!(stats(&chosen, id), body);
            let other = put(&mut chosen, p.other(), "Bear Cub", Zone::Battlefield);
            assert_eq!(chosen.can_block_pair(other, id), index == 1);
            let blink = put(&mut chosen, p, "Planar Incision", Zone::Hand);
            chosen.state.players[p.index()].mana = [0, 1, 0, 0, 0, 1];
            cast(&mut chosen, blink, Some(Target::Card(id)));
            pass_pair(&mut chosen);
            act(&mut chosen, entry_mode(1 - index));
            settle(&mut chosen);
            assert_eq!(chosen.counter_count(id, counter), 0);
            assert!(!chosen.keywords(id).contains(keyword));
            assert!(chosen.keywords(id).contains(if index == 0 {
                ability
            } else {
                Keywords::FLYING
            }));
            assert_eq!(chosen.counter_count(id, CounterKind::PlusOne), 2);
        }
    }
}

#[test]
fn first_strike_and_hexproof_entry_choices_change_combat_and_target_legality() {
    let p = Player::P1;
    let mut g = scenario(p);
    let attacker = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let glider = hand(&mut g, p, "Helica Glider");
    cast(&mut g, glider, None);
    pass_pair(&mut g);
    act(&mut g, entry_mode(1));
    settle(&mut g);
    let pteron = hand(&mut g, p, "Wingfold Pteron");
    cast(&mut g, pteron, None);
    pass_pair(&mut g);
    act(&mut g, entry_mode(1));
    settle(&mut g);
    let own = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, own, Some(Target::Card(pteron)));
    settle(&mut g);
    assert_eq!(g.object_view(pteron).damage, 2);
    act(&mut g, Action::Pass);
    let enemy = put(&mut g, p.other(), "Shock", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: enemy });
    reject(&mut g, target(pteron));
    act(&mut g, target(attacker));
    complete(&mut g);
    settle(&mut g);
    next_main(&mut g);
    let attacker = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    declare(&mut g, &[attacker]);
    pass_pair(&mut g);
    act(
        &mut g,
        Action::Block {
            attacker,
            blocker: glider,
        },
    );
    act(&mut g, Action::FinishBlockers);
    advance(&mut g, |game| game.state.step == Step::Main2);
    assert_eq!(g.object_view(attacker).zone, Zone::Graveyard);
    assert!(g.on_battlefield(glider));
    assert_eq!(g.object_view(glider).damage, 0);
}

#[test]
fn mentors_restrict_the_enter_target_then_count_all_current_keyword_bearers() {
    let p = Player::P1;
    for (name, cost, body, counter, keyword, printed) in [
        (
            "Keensight Mentor",
            [1, 0, 0, 0, 0, 1],
            (1, 4),
            CounterKind::Vigilance,
            Keywords::VIGILANCE,
            "Maned Serval",
        ),
        (
            "Wingspan Mentor",
            [0, 1, 0, 0, 0, 2],
            (1, 3),
            CounterKind::Flying,
            Keywords::FLYING,
            "Vulpikeet",
        ),
    ] {
        let mut g = scenario(p);
        let ally = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        let human = field(&mut g, p, "Checkpoint Officer");
        let foreign = field(&mut g, p.other(), printed);
        let natural = field(&mut g, p, printed);
        let mentor = hand(&mut g, p, name);
        cast(&mut g, mentor, None);
        pass_pair(&mut g);
        for wrong in [human, mentor, foreign] {
            reject(&mut g, target(wrong));
        }
        act(&mut g, target(ally));
        complete(&mut g);
        let mut lost = g.clone();
        lost.record_control(lost.object_ref(ally), p.other(), None);
        settle(&mut lost);
        assert_eq!(lost.counter_count(ally, counter), 0);
        settle(&mut g);
        assert_eq!(stats(&g, mentor), body);
        assert!(g.keywords(ally).contains(keyword));
        assert_eq!(g.counter_count(ally, counter), 1);
        g.state.players[p.index()].mana = cost;
        reject(&mut g, activate(mentor));
        next_main(&mut g);
        next_main(&mut g);
        g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 3];
        reject(&mut g, activate(mentor));
        g.state.players[p.index()].mana = cost;
        act(&mut g, activate(mentor));
        pay(&mut g);
        assert!(g.object_view(mentor).tapped);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        g.add_counter(human, counter, 1);
        let late = field(&mut g, p, printed);
        let mut removed = g.clone();
        removed.remove_all_counters(ally);
        removed.move_object(mentor, Zone::Graveyard);
        settle(&mut removed);
        assert_eq!(removed.counter_count(ally, CounterKind::PlusOne), 0);
        assert_eq!(removed.counter_count(natural, CounterKind::PlusOne), 1);
        settle(&mut g);
        for id in [human, natural, late, ally] {
            assert_eq!(g.counter_count(id, CounterKind::PlusOne), 1, "{name} {id}");
        }
        for id in [foreign, mentor] {
            assert_eq!(g.counter_count(id, CounterKind::PlusOne), 0);
        }
    }
}

#[test]
fn venturer_protects_the_chosen_parity_including_tokens_and_x_on_the_stack() {
    let p = Player::P0;
    let mut g = scenario(p);
    let id = hand(&mut g, p, "Lavabrink Venturer");
    let even = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let odd = put(&mut g, p.other(), "Serra Angel", Zone::Battlefield);
    let token =
        g.create_token_batch_capture(p.other(), Card::DrakeToken, 1, false, None, true)[0].card;
    cast(&mut g, id, None);
    pass_pair(&mut g);
    reject(&mut g, entry_mode(0));
    for parity in [ManaValueParity::Even, ManaValueParity::Odd] {
        let mut chosen = branch(
            g.clone(),
            Action::ChooseEntryValue {
                value: EntryChoiceValue::ManaValueParity(parity),
            },
        );
        settle(&mut chosen);
        assert_eq!(stats(&chosen, id), (3, 3));
        let protects_odd = parity == ManaValueParity::Odd;
        for (source, is_odd) in [(even, false), (odd, true), (token, false)] {
            let protected = protects_odd == is_odd;
            assert_eq!(chosen.can_block_pair(source, id), !protected);
            let mut hit = chosen.clone();
            for preventable in [true, false] {
                hit.apply_damage_batch(&[DamageEvent {
                    source: hit.damage_source(source),
                    target: Target::Card(id),
                    amount: 1,
                    combat: false,
                    preventable,
                }]);
                assert!(!hit.advance_replacements(false));
                assert_eq!(
                    hit.object_view(id).damage,
                    i128::from(!protected) + i128::from(!preventable)
                );
            }
        }
        for x in [1, 2] {
            let mut path = chosen.clone();
            let spell = put(&mut path, p, "Torch the Witness", Zone::Hand);
            act(&mut path, Action::AnnounceCast { card: spell });
            act(&mut path, Action::ChooseX { value: x });
            if (x == 2) == protects_odd {
                reject(&mut path, target(id));
            } else {
                act(&mut path, target(id));
                complete(&mut path);
                settle(&mut path);
                if x == 1 {
                    assert_eq!(path.object_view(id).damage, 2);
                } else {
                    assert_eq!(path.object_view(id).zone, Zone::Graveyard);
                }
            }
        }
        let aura = hand(&mut chosen, p, "Mystic Subdual");
        act(&mut chosen, Action::AnnounceCast { card: aura });
        if protects_odd {
            act(&mut chosen, target(id));
            complete(&mut chosen);
            settle(&mut chosen);
            assert!(chosen.can_block_pair(odd, id));
            let boost = hand(&mut chosen, p, "Solid Footing");
            cast(&mut chosen, boost, Some(Target::Card(id)));
            settle(&mut chosen);
            assert_eq!(
                chosen.object_view(boost).attached_to,
                Some(chosen.object_ref(id))
            );
            chosen.move_object(aura, Zone::Graveyard);
            chosen.state_based_actions();
            assert_eq!(chosen.object_view(boost).zone, Zone::Graveyard);
            assert!(!chosen.can_block_pair(odd, id));
        } else {
            reject(&mut chosen, target(id));
        }
    }
}

#[test]
fn broodmoth_sees_a_simultaneous_death_but_skips_opponents_and_flyers() {
    let p = Player::P0;
    let mut g = scenario(p);
    let moth = deploy(&mut g, "Luminous Broodmoth", [2, 0, 0, 0, 0, 2]);
    assert_eq!(stats(&g, moth), (3, 4));
    assert!(g.keywords(moth).contains(Keywords::FLYING));
    let ally = field(&mut g, p, "Maned Serval");
    let flyer = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    g.add_counter(flyer, CounterKind::Flying, 1);
    let other = field(&mut g, p.other(), "Maned Serval");
    let sweep = put(&mut g, p, "Day of Judgment", Zone::Hand);
    g.state.players[p.index()].mana = [2, 0, 0, 0, 0, 2];
    cast(&mut g, sweep, None);
    pass_pair(&mut g);
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    for card in [moth, flyer, other] {
        assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    }
    assert_eq!(g.counter_count(ally, CounterKind::Flying), 1);
    assert!(g.on_battlefield(ally) && !g.object_view(ally).tapped);
    field(&mut g, p, "Luminous Broodmoth");
    let kill = put(&mut g, p, "Murder", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 2, 0, 0, 1];
    cast(&mut g, kill, Some(Target::Card(ally)));
    settle(&mut g);
    assert_eq!(g.object_view(ally).zone, Zone::Graveyard);
}

#[test]
fn broodmoth_returns_only_surviving_cards_of_a_stolen_merge_to_the_owner() {
    let p = Player::P1;
    for token in [false, true] {
        let mut g = scenario(p);
        field(&mut g, p.other(), "Luminous Broodmoth");
        let host = if token {
            g.create_token_batch_capture(p, Card::from_catalogue_id(5252), 1, false, None, true)[0]
                .card
        } else {
            put(&mut g, p, "Bear Cub", Zone::Battlefield)
        };
        let octopus = merge(&mut g, host, "Sea-Dasher Octopus", blue(1), false);
        let cat = merge(&mut g, host, "Huntmaster Liger", white(2), false);
        settle(&mut g);
        assert_eq!(g.object_view(host).is_token(), token);
        g.record_control(g.object_ref(host), p.other(), None);
        let kill = put(&mut g, p, "Murder", Zone::Hand);
        g.state.players[p.index()].mana = [0, 0, 2, 0, 0, 1];
        cast(&mut g, kill, Some(Target::Card(host)));
        pass_pair(&mut g);
        order_departure(&mut g);
        assert_eq!(g.state.stack.len(), 1);
        for stale in [false, true] {
            let mut returned = g.clone();
            if stale {
                returned.move_object(cat, Zone::Exile);
                returned.move_object(cat, Zone::Graveyard);
            }
            pass_pair(&mut returned);
            for _ in 0..3 {
                if !matches!(returned.state.pending, Pending::EntryTimestamp { .. }) {
                    break;
                }
                choose(&mut returned, |a| {
                    matches!(a, Action::ChooseEntryTimestamp { .. })
                });
            }
            settle(&mut returned);
            for card in [host, octopus, cat] {
                let view = returned.object_view(card);
                if card == host && token {
                    assert_eq!(view.zone, Zone::Outside);
                } else if card == cat && stale {
                    assert_eq!(view.zone, Zone::Graveyard);
                } else {
                    assert_eq!(
                        (view.zone, view.controller, view.tapped),
                        (Zone::Battlefield, p, false)
                    );
                    assert_eq!(view.counters, Counters::of(CounterKind::Flying, 1));
                    assert!(view.keywords.contains(Keywords::FLYING));
                }
            }
            assert!(returned.observe(p).merged_permanents.is_empty());
        }
    }
}

#[test]
fn solid_footing_can_shrink_attack_damage_and_toggles_without_changing_power_damage() {
    let p = Player::P1;
    let mut g = scenario(p);
    let attacker = field(&mut g, p, "Savai Sabertooth");
    let other = field(&mut g, p.other(), "Crystacean");
    declare(&mut g, &[attacker]);
    g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 0];
    let aura = hand(&mut g, p, "Solid Footing");
    cast(&mut g, aura, Some(Target::Card(attacker)));
    settle(&mut g);
    assert_eq!(stats(&g, attacker), (4, 2));
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    g.add_counter(attacker, CounterKind::Vigilance, 1);
    let bite = put(&mut g, p, "Bite Down", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 1, 1];
    announce(&mut g, bite, &[Target::Card(attacker), Target::Card(other)]);
    settle(&mut g);
    assert_eq!(g.object_view(other).damage, 4);
    for keep in [false, true] {
        let mut combat = g.clone();
        if !keep {
            combat.remove_all_counters(attacker);
        }
        advance(&mut combat, |game| game.state.step == Step::Main2);
        assert_eq!(
            combat.state.players[p.other().index()].life,
            STARTING_LIFE - if keep { 2 } else { 4 }
        );
    }
}

#[test]
fn solid_footing_uses_a_vigilant_blockers_toughness_even_under_opposing_control() {
    let p = Player::P0;
    let mut g = scenario(p);
    let attacker = field(&mut g, p, "Crystacean");
    let blocker = field(&mut g, p.other(), "Maned Serval");
    declare(&mut g, &[attacker]);
    pass_pair(&mut g);
    act(&mut g, Action::Block { attacker, blocker });
    act(&mut g, Action::FinishBlockers);
    let aura = hand(&mut g, p, "Solid Footing");
    g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 0];
    cast(&mut g, aura, Some(Target::Card(blocker)));
    settle(&mut g);
    assert_eq!(stats(&g, blocker), (2, 5));
    advance(&mut g, |game| game.state.step == Step::Main2);
    assert_eq!(g.object_view(attacker).damage, 5);
    assert_eq!(g.object_view(blocker).damage, 1);
}

#[test]
fn capridor_converts_only_prevented_noncombat_damage_and_doubles_counter_placement() {
    let p = Player::P0;
    let mut g = scenario(p);
    let attacker = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let blocker = field(&mut g, p.other(), "Stormwild Capridor");
    assert!(g.keywords(blocker).contains(Keywords::FLYING));
    assert_eq!(stats(&g, blocker), (1, 3));
    put(&mut g, p.other(), "Doubling Season", Zone::Battlefield);
    declare(&mut g, &[attacker]);
    pass_pair(&mut g);
    act(&mut g, Action::Block { attacker, blocker });
    act(&mut g, Action::FinishBlockers);
    advance(&mut g, |game| game.state.step == Step::Main2);
    assert_eq!(g.object_view(blocker).damage, 2);
    assert_eq!(g.counter_count(blocker, CounterKind::PlusOne), 0);
    let burn = put(&mut g, p, "Shock", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 0, 1, 0, 0];
    cast(&mut g, burn, Some(Target::Card(blocker)));
    let mut prohibited = g.clone();
    prohibited.state.damage_prevention_prohibited = true;
    settle(&mut prohibited);
    assert_eq!(prohibited.object_view(blocker).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(blocker).damage, 2);
    assert_eq!(g.counter_count(blocker, CounterKind::PlusOne), 4);
    assert_eq!(stats(&g, blocker), (5, 7));
}

#[test]
fn capridor_survives_lethal_damage_in_a_batch_with_another_prevented_packet() {
    let p = Player::P1;
    let mut g = scenario(p);
    let goat = deploy(&mut g, "Stormwild Capridor", [1, 0, 0, 0, 0, 2]);
    let first = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let second = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let third = put(&mut g, p.other(), "Serra Angel", Zone::Battlefield);
    let hits = [
        (first, true, true, 2),
        (second, false, false, 1),
        (third, false, true, 4),
    ]
    .map(|(source, combat, preventable, amount)| DamageEvent {
        source: g.damage_source(source),
        target: Target::Card(goat),
        amount,
        combat,
        preventable,
    });
    g.apply_damage_batch(&hits);
    assert!(!g.advance_replacements(false));
    g.state_based_actions();
    assert!(g.on_battlefield(goat));
    assert_eq!(g.object_view(goat).damage, 3);
    assert_eq!(g.counter_count(goat, CounterKind::PlusOne), 4);
}

#[test]
fn subdual_blanks_existing_and_merged_abilities_but_later_grants_work() {
    let p = Player::P0;
    let mut g = scenario(p);
    let host = field(&mut g, p, "Mysterious Egg");
    g.add_counter(host, CounterKind::Vigilance, 1);
    let blank = hand(&mut g, p.other(), "Mystic Subdual");
    act(&mut g, Action::Pass);
    g.state.players[p.other().index()].mana = [0, 1, 0, 0, 0, 1];
    cast(&mut g, blank, Some(Target::Card(host)));
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].mana, [0; 6]);
    assert_eq!(stats(&g, host), (-2, 2));
    assert_eq!(g.counter_count(host, CounterKind::Vigilance), 1);
    assert!(!g.keywords(host).contains(Keywords::VIGILANCE));
    merge(&mut g, host, "Vulpikeet", white(2), true);
    assert!(g.state.stack.is_empty());
    assert_eq!(g.counter_count(host, CounterKind::PlusOne), 0);
    assert_eq!(stats(&g, host), (0, 3));
    assert!(!g.keywords(host).contains(Keywords::FLYING));
    let mut granted = g.clone();
    let grant = hand(&mut granted, p, "Spontaneous Flight");
    granted.state.players[p.index()].mana = [1, 0, 0, 0, 0, 2];
    cast(&mut granted, grant, Some(Target::Card(host)));
    settle(&mut granted);
    assert!(granted.keywords(host).contains(Keywords::FLYING));
    assert_eq!(stats(&granted, host), (2, 5));
    g.move_object(blank, Zone::Graveyard);
    assert!(
        g.keywords(host)
            .contains(Keywords::VIGILANCE.union(Keywords::FLYING))
    );
    assert_eq!(stats(&g, host), (2, 3));
    merge(&mut g, host, "Sea-Dasher Octopus", blue(1), false);
    settle(&mut g);
    assert_eq!(g.counter_count(host, CounterKind::PlusOne), 2);
}

#[test]
fn dolphin_restricts_all_blockers_of_another_attacker_even_after_losing_abilities() {
    for name in ["Phase Dolphin", "Clammy Prowler"] {
        let p = Player::P1;
        let mut g = scenario(p);
        let dolphin = field(&mut g, p, name);
        let ally = field(&mut g, p, "Maned Serval");
        let idle = field(&mut g, p, "Crystacean");
        let negative = field(&mut g, p.other(), "Maned Serval");
        let zero = put(&mut g, p.other(), "Aegis Turtle", Zone::Battlefield);
        let positive = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
        let lower = hand(&mut g, p, "Mystic Subdual");
        cast(&mut g, lower, Some(Target::Card(negative)));
        settle(&mut g);
        let blockers = [negative, zero, positive];
        assert_eq!(blockers.map(|id| stats(&g, id).0), [-1, 0, 2]);
        declare(&mut g, &[dolphin, ally]);
        for id in [dolphin, idle, positive] {
            reject(&mut g, target(id));
        }
        let mut g = branch(g, target(ally));
        complete(&mut g);
        settle(&mut g);
        let blank = hand(&mut g, p, "Mystic Subdual");
        g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 1];
        cast(&mut g, blank, Some(Target::Card(ally)));
        settle(&mut g);
        assert!(!g.keywords(ally).contains(Keywords::VIGILANCE));
        pass_pair(&mut g);
        for blocker in blockers {
            reject(
                &mut g,
                Action::Block {
                    attacker: ally,
                    blocker,
                },
            );
            assert!(g.legal_actions().contains(&Action::Block {
                attacker: dolphin,
                blocker
            }));
        }
        act(&mut g, Action::FinishBlockers);
        next_main(&mut g);
        next_main(&mut g);
        declare(&mut g, &[ally]);
        pass_pair(&mut g);
        for blocker in blockers {
            assert!(g.legal_actions().contains(&Action::Block {
                attacker: ally,
                blocker
            }));
        }
    }
}

#[test]
fn counter_prohibition_stops_entry_and_replacement_counters_but_not_prevention() {
    use rustmage_core::cards::authored::CardRules;

    const BARRIER: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CounterProhibition(1)],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &BARRIER)]);
    let p = Player::P1;
    let mut g = scenario(p);
    spawn(&mut g, p.other(), Card::HillGiant, Zone::Battlefield);
    let insect = hand(&mut g, p, "Adaptive Shimmerer");
    cast(&mut g, insect, None);
    settle(&mut g);
    assert_eq!(g.object_view(insect).zone, Zone::Graveyard);
    let glider = hand(&mut g, p, "Helica Glider");
    cast(&mut g, glider, None);
    pass_pair(&mut g);
    act(&mut g, entry_mode(0));
    settle(&mut g);
    assert_eq!(stats(&g, glider), (2, 2));
    assert_eq!(g.counter_count(glider, CounterKind::Flying), 0);
    assert!(!g.keywords(glider).contains(Keywords::FLYING));
    let goat = field(&mut g, p, "Stormwild Capridor");
    let burn = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, burn, Some(Target::Card(goat)));
    settle(&mut g);
    assert_eq!(g.object_view(goat).damage, 0);
    assert_eq!(stats(&g, goat), (1, 3));
}

#[test]
fn development_removes_a_tiger_target_and_the_human_discount_until_cleanup() {
    let p = Player::P0;
    let mut g = scenario(p);
    let officer = field(&mut g, p, "Checkpoint Officer");
    let tiger = hand(&mut g, p, "Patagia Tiger");
    let draw = hand(&mut g, p, "Of One Mind");
    cast(&mut g, tiger, None);
    pass_pair(&mut g);
    act(&mut g, target(officer));
    complete(&mut g);
    let mut changed = g.clone();
    let serpent = hand(&mut changed, p, "Startling Development");
    cast(&mut changed, serpent, Some(Target::Card(officer)));
    settle(&mut changed);
    assert_eq!(stats(&changed, officer), (4, 4));
    assert!(!changed.object_view(officer).has_subtype("Human"));
    changed.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
    reject(&mut changed, Action::AnnounceCast { card: draw });
    next_main(&mut changed);
    next_main(&mut changed);
    assert!(changed.object_view(officer).has_subtype("Human"));
    changed.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
    cast(&mut changed, draw, None);
    settle(&mut changed);
    assert_eq!(changed.state.players[p.index()].cards_drawn_this_turn, 3);
    settle(&mut g);
    assert_eq!(stats(&g, officer), (3, 4));
    g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
    cast(&mut g, draw, None);
    settle(&mut g);
    assert_eq!(g.hand_count(p), 2);
}

#[test]
fn symbiote_ignores_a_mutate_spell_copy_and_an_unrelated_creature() {
    let p = Player::P0;
    let mut g = scenario(p);
    field(&mut g, p, "Pollywog Symbiote");
    let bear = put(&mut g, p, "Bear Cub", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 1, 0];
    reject(&mut g, Action::AnnounceCast { card: bear });
    g.state.players[p.index()].mana[5] = 1;
    cast(&mut g, bear, None);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 0);
    let mutator = hand(&mut g, p, "Vulpikeet");
    let copy = put(&mut g, p, "Double Major", Zone::Hand);
    g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 2];
    cast(&mut g, mutator, None);
    assert_eq!(g.state.stack.len(), 2);
    g.state.players[p.index()].mana = [0, 1, 0, 0, 1, 0];
    cast(&mut g, copy, Some(Target::Spell(mutator)));
    pass_pair(&mut g);
    assert_eq!(g.state.stack.len(), 3);
    assert!(g.state.stack.last().unwrap().is_copy);
    pass_pair(&mut g);
    assert_eq!(g.state.stack.len(), 2);
    assert!(
        g.observe(p)
            .objects
            .iter()
            .any(|view| view.zone == Zone::Battlefield
                && view.is_token()
                && view.name == "Vulpikeet")
    );
    let drawn = g.top_library_card(p).unwrap();
    pass_pair(&mut g);
    act(&mut g, Action::Discard { card: drawn });
    settle(&mut g);
    assert!(g.on_battlefield(mutator));
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
}
