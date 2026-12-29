//! Pauper charge and quest counters, global modifiers and activated abilities.
use super::permanents::{activate, granted, play, pool, produce, resolve_on};
use crate::flows::{announce_activation, apply_raw_and_index, choose_targets, choose_when_ready};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn expeditions_may_bank_quest_counters_and_spend_three_as_a_cost() {
    for name in [
        "Ior Ruin Expedition",
        "Sunspring Expedition",
        "Khalni Heart Expedition",
        "Soul Stair Expedition",
    ] {
        let mut g = scenario(P);
        let source = play(&mut g, name, None);
        let action = Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::of(CounterKind::Quest, 3),
        };
        g.state.players[0].extra_land_plays_granted = 3;
        g.state.players[0].extra_land_plays_remaining = 3;
        for n in 0..=3 {
            reject(&mut g, action.clone());
            let card = put(&mut g, P, "Forest", Zone::Hand);
            act(&mut g, Action::PlayLand { card });
            choose_when_ready(&mut g, Action::ChooseOptional { accept: n > 0 });
            settle(&mut g);
            assert_eq!(g.counter_count(source, CounterKind::Quest), n);
        }
        let units = [0; 2].map(|_| put(&mut g, P, "Bear Cub", Zone::Graveyard));
        let lands = [0; 2].map(|_| put(&mut g, P, "Island", Zone::Library));
        apply_raw_and_index(&mut g, action);
        if name == "Soul Stair Expedition" {
            choose_targets(&mut g, &units.map(Target::Card));
        }
        if matches!(g.state.pending, Pending::PayCosts { .. }) {
            pay(&mut g);
        }
        assert_eq!(g.object_view(source).zone, Zone::Graveyard, "{name}");
        if name == "Khalni Heart Expedition" {
            for card in lands {
                choose_when_ready(&mut g, Action::ChooseSearch { card });
            }
            if g.legal_actions().contains(&Action::FinishSearch) {
                act(&mut g, Action::FinishSearch);
            }
        }
        settle(&mut g);
        match name {
            "Ior Ruin Expedition" => assert_eq!(g.state.players[0].cards_drawn_this_turn, 2),
            "Sunspring Expedition" => assert_eq!(g.state.players[0].life, 28),
            "Khalni Heart Expedition" => {
                for land in lands {
                    assert!(g.on_battlefield(land) && g.object_view(land).tapped);
                }
            }
            _ => {
                for unit in units {
                    assert_eq!(g.object_view(unit).zone, Zone::Hand);
                }
            }
        }
    }
}

#[test]
fn charge_counters_can_be_consumed_individually_or_with_the_source() {
    for name in [
        "Golden Urn",
        "Heliophial",
        "Golem Foundry",
        "Arcane Spyglass",
    ] {
        let mut g = scenario(P);
        if name == "Heliophial" {
            g.state.players[0].mana = pool("WWUBB");
        }
        let source = play(&mut g, name, None);
        for _ in 0..3 {
            match name {
                "Golden Urn" => crate::flows::start_step(&mut g, Step::Upkeep),
                "Golem Foundry" => {
                    let card = put(&mut g, P, "Bonesplitter", Zone::Hand);
                    cast(&mut g, card, None);
                }
                "Arcane Spyglass" => {
                    g.untap_active_player();
                    let land = put(&mut g, P, "Forest", Zone::Battlefield);
                    announce_activation(&mut g, source, 0);
                    super::permanents2::finish_cost(&mut g, land);
                    settle(&mut g);
                    assert_eq!(g.object_view(land).zone, Zone::Graveyard);
                    continue;
                }
                _ => break,
            }
            choose_when_ready(&mut g, Action::ChooseOptional { accept: true });
            settle(&mut g);
        }
        assert_eq!(g.counter_count(source, CounterKind::Charge), 3, "{name}");
        if matches!(name, "Golden Urn" | "Heliophial") {
            g.state.players[0].mana = pool("CC");
            activate(
                &mut g,
                source,
                0,
                (name == "Heliophial").then_some(Target::Player(Q)),
            );
            assert_eq!(g.object_view(source).zone, Zone::Graveyard);
            if name == "Golden Urn" {
                assert_eq!(g.state.players[0].life, 23);
            } else {
                assert_eq!(g.state.players[1].life, 17);
            }
        } else {
            let spyglass = name == "Arcane Spyglass";
            let action = Action::AnnounceActivate {
                card: source,
                ability: u16::from(spyglass),
                counter_payment: Counters::of(CounterKind::Charge, 3),
            };
            act(&mut g, action.clone());
            if matches!(g.state.pending, Pending::PayCosts { .. }) {
                pay(&mut g);
            }
            settle(&mut g);
            reject(&mut g, action);
            assert_eq!(g.counter_count(source, CounterKind::Charge), 0);
            if spyglass {
                assert_eq!(g.state.players[0].cards_drawn_this_turn, 4);
            } else {
                let ids = crate::flows::tokens(&g, P, Card(5273));
                assert_eq!(ids.len(), 1);
                assert_eq!(stats(&g, ids[0]), (3, 3));
                assert!(g.has_subtype(ids[0], "Golem"));
            }
        }
    }
}

#[test]
fn global_bonuses_check_controller_enchantment_and_combat_status() {
    for (name, x, kw) in [
        ("Goblin War Drums", 0, Keywords::MENACE),
        ("Spidersilk Armor", 1, Keywords::REACH),
    ] {
        let mut g = scenario(P);
        let own = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let source = play(&mut g, name, None);
        let later = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        for unit in [own, later] {
            assert_eq!(g.keywords(unit), kw);
            assert_eq!(stats(&g, unit), (2, 2 + x));
        }
        assert_eq!(stats(&g, enemy), (2, 2));
        assert_eq!(g.keywords(enemy), Keywords::NONE);
        g.move_object(source, Zone::Exile);
        assert_eq!(stats(&g, own), (2, 2));
        assert_eq!(g.keywords(later), Keywords::NONE);
    }
    let mut g = scenario(P);
    let first = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let idle = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let mark = play(&mut g, "Guardian's Magemark", Some(Target::Card(first)));
    assert!(g.keywords(mark).contains(Keywords::FLASH));
    assert_eq!(stats(&g, first), (3, 3));
    assert_eq!(stats(&g, idle), (2, 2));
    for unit in [idle, enemy] {
        play(&mut g, "Flight", Some(Target::Card(unit)));
    }
    assert_eq!(stats(&g, idle), (3, 3));
    assert_eq!(stats(&g, enemy), (2, 2));
    g.move_object(mark, Zone::Exile);
    assert_eq!(stats(&g, idle), (2, 2));
    let flute = play(&mut g, "Bone Flute", None);
    activate(&mut g, flute, 0, None);
    for unit in [first, idle, enemy] {
        assert_eq!(stats(&g, unit), (1, 2));
    }
    g.finish_cleanup();
    assert_eq!(stats(&g, first), (2, 2));
    for actor in [P, Q] {
        let mut g = scenario(P);
        put(&mut g, P, "Mightstone", Zone::Battlefield);
        let unit = put(&mut g, actor, "Bear Cub", Zone::Battlefield);
        let idle = put(&mut g, actor, "Bear Cub", Zone::Battlefield);
        assert_eq!(stats(&g, unit), (2, 2));
        g.state.active = actor;
        g.state.step = Step::Attackers;
        g.state.pending = Pending::Attackers;
        act(&mut g, Action::Attack { card: unit });
        act(&mut g, Action::FinishAttackers);
        assert_eq!(stats(&g, unit), (3, 2));
        assert_eq!(stats(&g, idle), (2, 2));
    }
}

#[test]
fn pestilence_checks_for_surviving_creatures_at_the_end_step() {
    let mut g = scenario(P);
    let source = play(&mut g, "Pestilence", None);
    let own = put(&mut g, P, "Savannah Lions", Zone::Battlefield);
    let other = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    activate(&mut g, source, 0, None);
    assert_eq!(g.object_view(own).zone, Zone::Graveyard);
    assert_eq!(g.object_view(other).damage, 1);
    for player in [P, Q] {
        assert_eq!(g.state.players[player.index()].life, 19);
    }
    let mut keep = g.clone();
    crate::flows::start_step(&mut keep, Step::End);
    settle(&mut keep);
    assert!(keep.on_battlefield(source));
    activate(&mut g, source, 0, None);
    assert_eq!(g.object_view(other).zone, Zone::Graveyard);
    crate::flows::start_step(&mut g, Step::End);
    let mut save = g.clone();
    put(&mut save, Q, "Bear Cub", Zone::Battlefield);
    settle(&mut save);
    assert!(save.on_battlefield(source));
    settle(&mut g);
    assert_eq!(g.object_view(source).zone, Zone::Graveyard);
}

#[test]
fn creature_spells_trigger_before_the_creature_enters() {
    for name in ["Onslaught", "Furious Assault"] {
        let mut g = scenario(P);
        let defender = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        play(&mut g, name, None);
        play(&mut g, "Bonesplitter", None);
        assert_eq!(g.state.players[1].life, 20);
        assert!(!g.object_view(defender).tapped);
        let unit = put(&mut g, P, "Hill Giant", Zone::Hand);
        cast(&mut g, unit, None);
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(unit),
            },
        );
        choose_targets(
            &mut g,
            &[if name == "Onslaught" {
                Target::Card(defender)
            } else {
                Target::Player(Q)
            }],
        );
        settle(&mut g);
        assert!(g.on_battlefield(unit));
        assert_eq!(g.object_view(defender).tapped, name == "Onslaught");
        assert_eq!(
            g.state.players[1].life,
            if name == "Furious Assault" { 19 } else { 20 }
        );
    }
    let mut g = scenario(P);
    let unit = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    play(&mut g, "Predatory Hunger", Some(Target::Card(unit)));
    play(&mut g, "Bear Cub", None);
    assert_eq!(g.counter_count(unit, CounterKind::PlusOne), 0);
    let card = put(&mut g, Q, "Bear Cub", Zone::Hand);
    g.state.active = Q;
    g.state.priority = Q;
    cast(&mut g, card, None);
    settle(&mut g);
    assert_eq!(g.counter_count(unit, CounterKind::PlusOne), 1);
}

#[test]
fn spellbombs_offer_colored_payment_when_sacrificed() {
    for (name, mana) in [
        ("Flight Spellbomb", "U"),
        ("Panic Spellbomb", "R"),
        ("Origin Spellbomb", "W"),
        ("Horizon Spellbomb", "G"),
        ("Nihil Spellbomb", "B"),
    ] {
        let mut g = scenario(P);
        let source = play(&mut g, name, None);
        let ally = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let unit = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let grave = put(&mut g, Q, "Squire", Zone::Graveyard);
        let land = put(&mut g, P, "Island", Zone::Library);
        put(&mut g, P, "Forest", Zone::Library);

        // The draw belongs to a graveyard trigger, independent of the activated ability.
        let mut destroyed = g.clone();
        let removal = put(&mut destroyed, P, "Disenchant", Zone::Hand);
        cast(&mut destroyed, removal, Some(Target::Card(source)));
        choose_when_ready(
            &mut destroyed,
            Action::PayResolutionMana {
                payment: pool(mana),
            },
        );
        settle(&mut destroyed);
        assert_eq!(destroyed.object_view(source).zone, Zone::Graveyard);
        assert_eq!(
            destroyed.state.players[0].cards_drawn_this_turn, 1,
            "{name}"
        );

        let mut replaced = g.clone();
        put(&mut replaced, Q, "Rest in Peace", Zone::Battlefield);
        resolve_on(&mut replaced, "Disenchant", source);
        assert_eq!(replaced.object_view(source).zone, Zone::Exile);
        assert_eq!(replaced.state.players[0].cards_drawn_this_turn, 0, "{name}");

        announce_activation(&mut g, source, 0);
        match name {
            "Flight Spellbomb" | "Panic Spellbomb" => choose_targets(&mut g, &[Target::Card(unit)]),
            "Nihil Spellbomb" => choose_targets(&mut g, &[Target::Player(Q)]),
            _ => {}
        }
        if matches!(g.state.pending, Pending::PayCosts { .. }) {
            pay(&mut g);
        }
        assert_eq!(g.object_view(source).zone, Zone::Graveyard);
        crate::flows::checkpoint(&mut g, Action::DeclineResolutionMana);
        let request = g.observe(P).resolution_payment.unwrap();
        assert_eq!(request.payer, P, "{name}");
        assert_eq!(request.cost.generic, 0, "{name}");
        assert_eq!(request.cost.colored, pool(mana), "{name}");
        assert!(request.costs.is_empty(), "{name}");
        reject(&mut g, Action::PayResolutionMana { payment: pool("C") });
        for paid in [false, true] {
            let mut copy = g.clone();
            let cost = if paid {
                Action::PayResolutionMana {
                    payment: pool(mana),
                }
            } else {
                Action::DeclineResolutionMana
            };
            apply_raw_and_index(&mut copy, cost);
            if name == "Horizon Spellbomb" {
                choose_when_ready(&mut copy, Action::ChooseSearch { card: land });
                if copy.legal_actions().contains(&Action::FinishSearch) {
                    act(&mut copy, Action::FinishSearch);
                }
            }
            settle(&mut copy);
            assert_eq!(
                copy.state.players[0].cards_drawn_this_turn,
                u64::from(paid),
                "{name}"
            );
            match name {
                "Panic Spellbomb" => assert!(!copy.can_block_pair(unit, ally)),
                "Flight Spellbomb" => assert!(copy.keywords(unit).contains(Keywords::FLYING)),
                "Nihil Spellbomb" => {
                    assert_eq!(copy.object_view(grave).zone, Zone::Exile);
                    assert_eq!(copy.object_view(source).zone, Zone::Graveyard);
                }
                "Origin Spellbomb" => {
                    assert_eq!(crate::flows::tokens(&copy, P, Card(15266)).len(), 1)
                }
                _ => assert_eq!(copy.object_view(land).zone, Zone::Hand),
            }
        }
    }
}

#[test]
fn graveyard_recycling_and_food_use_the_owners_library() {
    let mut g = scenario(P);
    let own = put(&mut g, P, "Shock", Zone::Graveyard);
    let other = put(&mut g, Q, "Squire", Zone::Graveyard);
    let bauble = play(&mut g, "Conjurer's Bauble", None);
    announce_activation(&mut g, bauble, 0);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    let mut empty = g.clone();
    act(&mut empty, Action::FinishTargets);
    if matches!(empty.state.pending, Pending::PayCosts { .. }) {
        pay(&mut empty);
    }
    settle(&mut empty);
    assert_eq!(empty.state.players[0].cards_drawn_this_turn, 1);
    assert_eq!(empty.object_view(own).zone, Zone::Graveyard);
    choose_targets(&mut g, &[Target::Card(own)]);
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    assert_eq!(g.state.players[0].library.first(), Some(&own));
    assert_eq!(g.object_view(bauble).zone, Zone::Graveyard);
    let vessel = put(&mut g, P, "Vessel of Endless Rest", Zone::Hand);
    cast(&mut g, vessel, None);
    choose_when_ready(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    settle(&mut g);
    assert_eq!(g.state.players[1].library.first(), Some(&other));
    g.state.players[0].mana = [0; 6];
    produce(&mut g, vessel, pool("G"));
    assert_eq!(g.state.players[0].mana, pool("G"));
    let mut g = scenario(P);
    let card = g.top_library_card(P).unwrap();
    let food = put(&mut g, P, "Lembas", Zone::Hand);
    cast(&mut g, food, None);
    choose_when_ready(
        &mut g,
        Action::ArrangeLibrary {
            card,
            destination: LibraryDestination::Bottom,
        },
    );
    settle(&mut g);
    assert_eq!(g.state.players[0].library.first(), Some(&card));
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    activate(&mut g, food, 0, None);
    assert_eq!(g.state.players[0].life, 23);
    assert_eq!(g.object_view(food).zone, Zone::Library);
    assert!(g.state.players[0].library.contains(&food));
}

#[test]
fn scrolls_check_controlled_subtypes_on_resolution() {
    for mine in [false, true] {
        let mut g = scenario(P);
        let player = if mine { P } else { Q };
        put(&mut g, player, "Tormented Angel", Zone::Battlefield);
        put(&mut g, player, "Renegade Demon", Zone::Battlefield);
        let source = play(&mut g, "Scroll of Avacyn", None);
        activate(&mut g, source, 0, None);
        assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
        assert_eq!(g.state.players[0].life, if mine { 25 } else { 20 });
        let source = play(&mut g, "Scroll of Griselbrand", None);
        let card = put(&mut g, Q, "Island", Zone::Hand);
        announce_activation(&mut g, source, 0);
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Player(P),
            },
        );
        choose_targets(&mut g, &[Target::Player(Q)]);
        pay(&mut g);
        choose_when_ready(&mut g, Action::Discard { card });
        settle(&mut g);
        assert_eq!(g.object_view(card).zone, Zone::Graveyard);
        assert_eq!(g.state.players[1].life, if mine { 17 } else { 20 });
    }
}

#[test]
fn animate_permanents_through_cleanup_without_losing_artifact_or_land() {
    for (name, pt, subtype) in [
        ("Dire Mimic", 5, "Shapeshifter"),
        ("Fountain of Ichor", 3, "Dinosaur"),
        ("Guardian Idol", 2, "Golem"),
        ("Glint Hawk Idol", 2, "Bird"),
    ] {
        let mut g = scenario(P);
        let source = play(&mut g, name, None);
        assert_eq!(g.object_view(source).tapped, subtype == "Golem");
        assert_eq!(
            g.keywords(source).contains(Keywords::FLASH),
            subtype == "Shapeshifter"
        );
        assert!(!g.is_creature(source));
        if subtype == "Bird" {
            let mut copy = g.clone();
            let another = put(&mut copy, P, "Bonesplitter", Zone::Hand);
            cast(&mut copy, another, None);
            choose_when_ready(&mut copy, Action::ChooseOptional { accept: true });
            settle(&mut copy);
            assert!(copy.keywords(source).contains(Keywords::FLYING));
            assert_eq!(stats(&copy, source), (2, 2));
        } else {
            let mut copy = g.clone();
            copy.untap_active_player();
            copy.state.players[0].mana = [0; 6];
            let output = pool(if subtype == "Golem" { "C" } else { "R" });
            produce(&mut copy, source, output);
            assert_eq!(copy.state.players[0].mana, output);
            assert_eq!(copy.on_battlefield(source), subtype != "Shapeshifter");
        }
        activate(&mut g, source, u16::from(subtype != "Bird"), None);
        assert!(g.has_subtype(source, subtype));
        assert_eq!(g.object_view(source).kinds & 17, 17);
        assert_eq!(
            g.keywords(source).contains(Keywords::FLYING),
            subtype == "Bird"
        );
        assert_eq!(stats(&g, source), (pt, pt));
        g.finish_cleanup();
        assert!(!g.is_creature(source));
    }
    let mut g = scenario(P);
    let land = put(&mut g, Q, "Forest", Zone::Battlefield);
    let bomb = play(&mut g, "Lifespark Spellbomb", None);
    let mut copy = g.clone();
    activate(&mut copy, bomb, 1, None);
    assert_eq!(copy.state.players[0].cards_drawn_this_turn, 1);
    activate(&mut g, bomb, 0, Some(Target::Card(land)));
    assert_eq!(g.object_view(land).kinds & 3, 3);
    assert_eq!(stats(&g, land), (3, 3));
    g.finish_cleanup();
    assert!(!g.is_creature(land));
    assert_eq!(g.object_view(bomb).zone, Zone::Graveyard);
}

#[test]
fn artifact_and_color_filters_select_the_correct_creature() {
    let mut g = scenario(P);
    let unit = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let artifact = put(&mut g, Q, "Palladium Myr", Zone::Battlefield);
    let source = play(&mut g, "Ashnod's Transmogrant", None);
    announce_activation(&mut g, source, 0);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(artifact),
        },
    );
    choose_targets(&mut g, &[Target::Card(unit)]);
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    settle(&mut g);
    g.finish_cleanup();
    assert_eq!(g.object_view(unit).kinds & 17, 17);
    assert_eq!(g.counter_count(unit, CounterKind::PlusOne), 1);
    assert_eq!(g.object_view(source).zone, Zone::Graveyard);
    let mut g = scenario(P);
    let source = play(&mut g, "Escape Routes", None);
    let foreign = put(&mut g, Q, "Squire", Zone::Battlefield);
    let green = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    for name in ["Squire", "Walking Corpse"] {
        let unit = put(&mut g, P, name, Zone::Battlefield);
        announce_activation(&mut g, source, 0);
        for id in [green, foreign] {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(id),
                },
            );
        }
        choose_targets(&mut g, &[Target::Card(unit)]);
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.object_view(unit).zone, Zone::Hand);
    }
}

#[test]
fn glasses_show_a_hand_only_to_their_controller() {
    let mut g = scenario(P);
    let secret = put(&mut g, Q, "Squire", Zone::Hand);
    let source = play(&mut g, "Glasses of Urza", None);
    announce_activation(&mut g, source, 0);
    choose_targets(&mut g, &[Target::Player(Q)]);
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    let action = Action::ChooseHandCard { object: None };
    crate::flows::checkpoint(&mut g, action.clone());
    let hand = g.observe(P).hand_choice.unwrap();
    assert_eq!(hand.kind, HandChoiceKind::LookOnly);
    assert!(hand.inspected_cards.unwrap().iter().any(|o| o.id == secret));
    assert!(g.observe(Q).hand_choice.is_none());
    apply_raw_and_index(&mut g, action);
    settle(&mut g);
    assert_eq!(g.object_view(secret).zone, Zone::Hand);
    assert!(g.object_view(source).tapped);
}

#[test]
fn cycling_discards_the_enchantment_in_place_of_casting_it() {
    for (name, x, y, basic) in [
        ("Sicken", -1, -1, false),
        ("Savage Hunger", 1, 0, false),
        ("World-Weary", -4, -4, true),
        ("Battle Plan", 2, 0, true),
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, "Ancient Brontodon", Zone::Battlefield);
        let card = put(&mut g, P, name, Zone::Hand);
        let mut copy = g.clone();
        let land = put(&mut copy, P, "Mountain", Zone::Library);
        announce_activation(&mut copy, card, 0);
        pay(&mut copy);
        if basic {
            choose_when_ready(&mut copy, Action::ChooseSearch { card: land });
            if copy.legal_actions().contains(&Action::FinishSearch) {
                act(&mut copy, Action::FinishSearch);
            }
        }
        settle(&mut copy);
        assert_eq!(copy.object_view(card).zone, Zone::Graveyard);
        assert_eq!(copy.object_view(land).zone, Zone::Hand);
        assert_eq!(
            copy.state.players[0].cards_drawn_this_turn,
            u64::from(!basic)
        );
        if name == "Battle Plan" {
            cast(&mut g, card, None);
            settle(&mut g);
            crate::flows::start_step(&mut g, Step::BeginCombat);
            choose_targets(&mut g, &[Target::Card(unit)]);
        } else {
            cast(&mut g, card, Some(Target::Card(unit)));
        }
        settle(&mut g);
        assert_eq!(stats(&g, unit), (9 + x, 9 + y), "{name}");
        assert_eq!(
            g.keywords(unit).contains(Keywords::TRAMPLE),
            name == "Savage Hunger"
        );
    }
}

#[test]
fn token_creators_assign_haste_vigilance_and_automatic_attachment() {
    let mut g = scenario(P);
    let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let hero = play(&mut g, "Akroan Crusader", None);
    let aura = play(&mut g, "Cartouche of Solidarity", Some(Target::Card(hero)));
    assert_eq!(stats(&g, hero), (2, 2));
    assert!(g.keywords(hero).contains(Keywords::FIRST_STRIKE));
    for (kind, subtype, kw) in [
        (16002, "Warrior", Keywords::VIGILANCE),
        (16003, "Soldier", Keywords::HASTE),
    ] {
        let ids = crate::flows::tokens(&g, P, Card(kind));
        assert_eq!(ids.len(), 1);
        assert_eq!(stats(&g, ids[0]), (1, 1));
        assert!(g.has_subtype(ids[0], subtype));
        assert_eq!(g.keywords(ids[0]), kw);
    }
    resolve_on(&mut g, "Disenchant", aura);
    assert_eq!(stats(&g, hero), (1, 1));
    assert_eq!(crate::flows::tokens(&g, P, Card(16003)).len(), 1);
    let gear = play(&mut g, "Headsplitter", None);
    let ids = crate::flows::tokens(&g, P, Card(16004));
    assert_eq!(ids.len(), 1);
    let assassin = ids[0];
    assert_eq!(
        g.object_view(gear).attached_to,
        Some(g.object_ref(assassin))
    );
    assert_eq!(stats(&g, assassin), (2, 1));
    assert_eq!(g.keywords(assassin), Keywords::MENACE);
    assert!(g.has_subtype(assassin, "Assassin"));
    activate(&mut g, gear, 0, Some(Target::Card(ally)));
    assert_eq!(stats(&g, assassin), (1, 1));
    assert_eq!(stats(&g, ally), (3, 2));
}

#[test]
fn ward_and_exile_on_chains_of_custody_end_with_the_aura() {
    let mut g = scenario(P);
    let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let victim = put(&mut g, Q, "Bonesplitter", Zone::Battlefield);
    let land = put(&mut g, Q, "Island", Zone::Battlefield);
    let aura = put(&mut g, P, "Chains of Custody", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(ally)));
    crate::flows::checkpoint(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(victim),
        },
    );
    for wrong in [land, ally] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(wrong),
            },
        );
    }
    choose_targets(&mut g, &[Target::Card(victim)]);
    settle(&mut g);
    assert_eq!(g.object_view(victim).zone, Zone::Exile);
    let bounce = put(&mut g, Q, "Unsummon", Zone::Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, bounce, Some(Target::Card(ally)));
    crate::flows::checkpoint(&mut g, Action::DeclineResolutionMana);
    let mut paid = g.clone();
    apply_raw_and_index(
        &mut paid,
        Action::PayResolutionMana {
            payment: pool("CC"),
        },
    );
    settle(&mut paid);
    assert_eq!(paid.object_view(ally).zone, Zone::Hand);
    assert_eq!(paid.object_view(aura).zone, Zone::Graveyard);
    assert!(paid.on_battlefield(victim));
    act(&mut g, Action::DeclineResolutionMana);
    settle(&mut g);
    assert!(g.on_battlefield(ally) && g.on_battlefield(aura));
    assert_eq!(g.object_view(victim).zone, Zone::Exile);
}

#[test]
fn auras_grant_tap_abilities_to_creatures_and_lands() {
    for name in ["Hostile Realm", "Malicious Intent", "Skygames"] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let blocker = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let bearer = put(
            &mut g,
            P,
            if name == "Malicious Intent" {
                "Bear Cub"
            } else {
                "Forest"
            },
            Zone::Battlefield,
        );
        let source = play(&mut g, name, Some(Target::Card(bearer)));
        if name == "Skygames" {
            let mut copy = g.clone();
            copy.state.step = Step::BeginCombat;
            let grantor = copy.object_ref(source);
            reject(
                &mut copy,
                Action::AnnounceAttachedAbility {
                    grantor,
                    ability: 0,
                },
            );
        }
        assert!(g.can_block_pair(blocker, unit));
        granted(
            &mut g,
            source,
            0,
            Some(Target::Card(if name == "Skygames" {
                unit
            } else {
                blocker
            })),
        );
        assert!(g.object_view(bearer).tapped);
        assert!(!g.can_block_pair(blocker, unit));
        assert_eq!(
            g.keywords(unit).contains(Keywords::FLYING),
            name == "Skygames"
        );
        g.finish_cleanup();
        g.finish_cleanup();
        assert_eq!(g.state.active, P);
        assert!(g.can_block_pair(blocker, unit));
    }
}

#[test]
fn upkeep_costs_and_attacking_sacrifice_the_right_aura() {
    for (name, price) in [("Thirst", "U"), ("Melancholy", "B")] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let aura = play(&mut g, name, Some(Target::Card(unit)));
        assert!(g.object_view(unit).tapped);
        g.untap_active_player();
        assert!(g.object_view(unit).tapped);
        crate::flows::start_step(&mut g, Step::Upkeep);
        g.state.players[0].mana = pool(price);
        crate::flows::checkpoint(&mut g, Action::DeclineResolutionMana);
        let mut paid = g.clone();
        act(
            &mut paid,
            Action::PayResolutionMana {
                payment: pool(price),
            },
        );
        settle(&mut paid);
        assert!(paid.on_battlefield(aura));
        act(&mut g, Action::DeclineResolutionMana);
        settle(&mut g);
        assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
        g.untap_active_player();
        assert!(!g.object_view(unit).tapped);
    }
    let mut g = scenario(P);
    let unit = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let cocoon = play(&mut g, "Primal Cocoon", Some(Target::Card(unit)));
    crate::flows::start_step(&mut g, Step::Upkeep);
    settle(&mut g);
    assert_eq!(g.counter_count(unit, CounterKind::PlusOne), 1);
    crate::flows::attack(&mut g, unit);
    settle(&mut g);
    assert_eq!(g.object_view(cocoon).zone, Zone::Graveyard);
    let mut g = scenario(P);
    let unit = put(&mut g, Q, "Ancient Brontodon", Zone::Battlefield);
    play(&mut g, "Fatal Attraction", Some(Target::Card(unit)));
    assert_eq!(g.object_view(unit).damage, 2);
    crate::flows::start_step(&mut g, Step::Upkeep);
    settle(&mut g);
    assert_eq!(g.object_view(unit).damage, 6);
}

#[test]
fn enchant_restrictions_apply_to_legal_targets_and_remain_live() {
    for name in ["Suppression Bonds", "Roots"] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, "Palladium Myr", Zone::Battlefield);
        let flier = put(&mut g, Q, "Wind Drake", Zone::Battlefield);
        let land = put(&mut g, Q, "Forest", Zone::Battlefield);
        let aura = put(&mut g, P, name, Zone::Hand);
        act(&mut g, Action::AnnounceCast { card: aura });
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(land),
            },
        );
        if name == "Roots" {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(flier),
                },
            );
        }
        choose_targets(&mut g, &[Target::Card(unit)]);
        pay(&mut g);
        settle(&mut g);
        if name == "Roots" {
            assert!(g.object_view(unit).tapped);
            g.untap_active_player();
            assert!(g.object_view(unit).tapped);
            play(&mut g, "Flight", Some(Target::Card(unit)));
            assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
        } else {
            assert!(g.combat_restricted(unit, true) && g.combat_restricted(unit, false));
            assert!(!g.legal_actions().iter().any(|a|matches!(a,Action::ActivateMana{card,..}|Action::AnnounceMana{card,..}if *card==unit)));
        }
    }
}

#[test]
fn mana_aura_bonus_follows_the_player_tapping_the_land() {
    for name in ["Fertile Ground", "Verdant Haven"] {
        for player in [P, Q] {
            let mut g = scenario(P);
            let card = put(&mut g, player, "Forest", Zone::Battlefield);
            play(&mut g, name, Some(Target::Card(card)));
            assert_eq!(
                g.state.players[0].life,
                if name == "Verdant Haven" { 22 } else { 20 }
            );
            g.state.players[player.index()].mana = [0; 6];
            if player == Q {
                act(&mut g, Action::Pass);
            }
            apply_raw_and_index(&mut g, Action::TapMana { card });
            assert_eq!(g.actor(), Some(player));
            for color in ["W", "U", "B", "R", "G"] {
                let mut copy = g.clone();
                act(
                    &mut copy,
                    Action::ChooseMana {
                        production: pool(color),
                    },
                );
                assert_eq!(
                    copy.state.players[player.index()].mana,
                    pool(&format!("G{color}"))
                );
            }
        }
    }
}

#[test]
fn returned_auras_move_to_specific_zones() {
    let mut g = scenario(P);
    let unit = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let source = play(&mut g, "Vineweft", Some(Target::Card(unit)));
    assert_eq!(stats(&g, unit), (3, 3));
    reject(
        &mut g,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    resolve_on(&mut g, "Disenchant", source);
    activate(&mut g, source, 0, None);
    assert_eq!(g.object_view(source).zone, Zone::Hand);
    let hope = play(&mut g, "Soaring Hope", Some(Target::Card(unit)));
    assert_eq!(g.state.players[0].life, 23);
    assert!(g.keywords(unit).contains(Keywords::FLYING));
    activate(&mut g, hope, 0, None);
    assert_eq!(g.top_library_card(P), Some(hope));
    assert_eq!(g.keywords(unit), Keywords::NONE);
    play(&mut g, "Necromantic Thirst", Some(Target::Card(unit)));
    let other = put(&mut g, P, "Hill Giant", Zone::Graveyard);
    let foreign = put(&mut g, Q, "Squire", Zone::Graveyard);
    crate::flows::attack(&mut g, unit);
    crate::flows::advance(&mut g, |g| g.state.step == Step::CombatDamage);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(foreign),
        },
    );
    choose_targets(&mut g, &[Target::Card(other)]);
    choose_when_ready(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    assert_eq!(g.object_view(other).zone, Zone::Hand);
}

#[test]
fn grantors_require_the_bearers_controller_to_pay_additional_costs() {
    for name in ["Oblivion Crown", "Lunarch Mantle", "Immobilizing Ink"] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let aura = play(&mut g, name, Some(Target::Card(unit)));
        assert_eq!(
            g.keywords(aura).contains(Keywords::FLASH),
            name == "Oblivion Crown"
        );
        let sac = name == "Lunarch Mantle";
        let base = if sac { 4 } else { 2 };
        assert_eq!(stats(&g, unit), (base, base));
        if name == "Immobilizing Ink" {
            g.state.objects[unit as usize].tapped = true;
            g.untap_active_player();
            assert!(g.object_view(unit).tapped);
        }
        let fodder = put(
            &mut g,
            P,
            "Forest",
            if sac { Zone::Battlefield } else { Zone::Hand },
        );
        let grantor = g.object_ref(aura);
        act(
            &mut g,
            Action::AnnounceAttachedAbility {
                grantor,
                ability: 0,
            },
        );
        super::permanents2::finish_cost(&mut g, fodder);
        settle(&mut g);
        assert_eq!(g.object_view(fodder).zone, Zone::Graveyard);
        assert!(!g.object_view(unit).tapped);
        assert_eq!(g.keywords(unit).contains(Keywords::FLYING), sac);
        if name == "Oblivion Crown" {
            assert_eq!(stats(&g, unit), (3, 3));
        }
        g.finish_cleanup();
        assert_eq!(stats(&g, unit), (base, base));
        assert_eq!(g.keywords(unit), Keywords::NONE);
    }
}

#[test]
fn removing_enchantments_and_countering_them_use_different_targets() {
    let mut g = scenario(P);
    let source = play(&mut g, "Arenson's Aura", None);
    let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let black = put(&mut g, Q, "Walking Corpse", Zone::Battlefield);
    let chime = play(&mut g, "Chime of Night", Some(Target::Card(ally)));
    let other = put(&mut g, Q, "Goblin War Drums", Zone::Battlefield);
    announce_activation(&mut g, source, 0);
    choose_targets(&mut g, &[Target::Card(other)]);
    // Sacrificing the Chime goes directly from payment to its trigger's target choice.
    for _ in 0..8 {
        if matches!(g.state.pending, Pending::Targets { .. } | Pending::Priority) {
            break;
        }
        choose(&mut g, |action| match action {
            Action::ChooseAdditionalCost { object } => object.card == chime,
            Action::BeginOrderedCosts
            | Action::ChooseActivationCost { .. }
            | Action::FinishAdditionalCostGroup
            | Action::PayCosts { .. } => true,
            _ => false,
        });
    }
    crate::flows::checkpoint(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(black),
        },
    );
    choose_targets(&mut g, &[Target::Card(enemy)]);
    settle(&mut g);
    for card in [other, chime, enemy] {
        assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    }
    assert!(g.on_battlefield(ally) && g.on_battlefield(black));
    let spell = put(&mut g, P, "Holy Strength", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(ally)));
    activate(&mut g, source, 1, Some(Target::Spell(spell)));
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(stats(&g, ally), (2, 2));
}
