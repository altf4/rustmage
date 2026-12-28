//! Pauper player Auras, combat restrictions and conditional effects.
use super::permanents::{activate, play, resolve_on};
use crate::flows::{announce_activation, apply_raw_and_index, choose_targets, choose_when_ready};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn curses_trigger_only_during_the_enchanted_players_upkeep() {
    for name in ["Curse of the Bloody Tome", "Curse of Oblivion"] {
        let mut g = scenario(P);
        let cards = [0; 3].map(|_| put(&mut g, Q, "Forest", Zone::Graveyard));
        play(&mut g, name, Some(Target::Player(Q)));
        crate::flows::start_step(&mut g, Step::Upkeep);
        settle(&mut g);
        assert_eq!(g.state.players[0].library.len(), 8);
        g.state.active = Q;
        crate::flows::start_step(&mut g, Step::Upkeep);
        if name == "Curse of Oblivion" {
            for id in [cards[0], cards[2]] {
                let object = g.object_ref(id);
                choose_when_ready(&mut g, Action::Sacrifice { object });
            }
        }
        settle(&mut g);
        if name == "Curse of Oblivion" {
            for id in [cards[0], cards[2]] {
                assert_eq!(g.object_view(id).zone, Zone::Exile);
            }
            assert_eq!(g.object_view(cards[1]).zone, Zone::Graveyard);
        } else {
            assert_eq!(g.state.players[1].library.len(), 6);
        }
    }
}

#[test]
fn upkeep_abilities_on_the_aura_and_creature_have_distinct_controllers() {
    let mut g = scenario(P);
    let unit = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let victim = put(&mut g, P, "Squire", Zone::Battlefield);
    let theirs = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let black = put(&mut g, P, "Demonic Appetite", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: black });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(theirs),
        },
    );
    choose_targets(&mut g, &[Target::Card(unit)]);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, unit), (5, 5));
    play(
        &mut g,
        "Pillory of the Sleepless",
        Some(Target::Card(theirs)),
    );
    assert!(g.combat_restricted(theirs, true) && g.combat_restricted(theirs, false));
    crate::flows::start_step(&mut g, Step::Upkeep);
    let object = g.object_ref(victim);
    choose_when_ready(&mut g, Action::Sacrifice { object });
    settle(&mut g);
    assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(g.state.players[0].life, 20);
    assert_eq!(g.state.players[1].life, 20);
    g.state.active = Q;
    crate::flows::start_step(&mut g, Step::Upkeep);
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 19);
    assert!(g.on_battlefield(unit));
}

#[test]
fn conditional_combat_restrictions_track_human_status_and_threshold() {
    for name in ["Bear Cub", "Squire"] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, name, Zone::Battlefield);
        let (p, t) = stats(&g, unit);
        play(&mut g, "Bonds of Faith", Some(Target::Card(unit)));
        let human = name == "Squire";
        assert_eq!(stats(&g, unit), if human { (p + 2, t + 2) } else { (p, t) });
        assert_eq!(g.combat_restricted(unit, true), !human);
        assert_eq!(g.combat_restricted(unit, false), !human);
        if !human {
            let gear = play(&mut g, "Runed Stalactite", None);
            activate(&mut g, gear, 0, Some(Target::Card(unit)));
            assert_eq!(stats(&g, unit), (p + 3, t + 3));
            assert!(!g.combat_restricted(unit, true));
        }
    }
    let mut g = scenario(P);
    let unit = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    play(&mut g, "Kirtar's Desire", Some(Target::Card(unit)));
    for _ in 0..6 {
        put(&mut g, P, "Forest", Zone::Graveyard);
    }
    assert!(g.combat_restricted(unit, true));
    assert!(!g.combat_restricted(unit, false));
    let seventh = put(&mut g, P, "Forest", Zone::Graveyard);
    assert!(g.combat_restricted(unit, false));
    g.move_object(seventh, Zone::Exile);
    assert!(!g.combat_restricted(unit, false));
}

#[test]
fn kicking_prison_barricade_allows_attacks_with_defender() {
    for kicked in [false, true] {
        let mut g = scenario(P);
        let card = put(&mut g, P, "Prison Barricade", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card });
        act(&mut g, Action::ChooseKicker { pay: kicked });
        pay(&mut g);
        settle(&mut g);
        assert!(g.keywords(card).contains(Keywords::DEFENDER));
        assert_eq!(
            g.counter_count(card, CounterKind::PlusOne),
            u64::from(kicked)
        );
        assert_eq!(stats(&g, card), if kicked { (2, 4) } else { (1, 3) });
        g.state.objects[card as usize].summoning_sick = false;
        g.state.step = Step::Attackers;
        g.state.pending = Pending::Attackers;
        if kicked {
            apply_raw_and_index(&mut g, Action::Attack { card });
        } else {
            reject(&mut g, Action::Attack { card });
        }
    }
}

#[test]
fn the_vessels_choose_a_hand_to_exile_or_reveal_and_pick_a_new_permanent() {
    let mut g = scenario(P);
    let hand = [0; 3].map(|_| put(&mut g, Q, "Bear Cub", Zone::Hand));
    let vessel = play(&mut g, "Vessel of Malignity", None);
    let mut combat = g.clone();
    combat.state.step = Step::BeginCombat;
    reject(
        &mut combat,
        Action::AnnounceActivate {
            card: vessel,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    announce_activation(&mut g, vessel, 0);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    choose_targets(&mut g, &[Target::Player(Q)]);
    pay(&mut g);
    for card in [hand[0], hand[1]] {
        let object = g.object_ref(card);
        crate::flows::checkpoint(&mut g, Action::SelectResolutionExile { object });
        assert_eq!(g.actor(), Some(Q));
        act(&mut g, Action::SelectResolutionExile { object });
    }
    settle(&mut g);
    for card in [hand[0], hand[1]] {
        assert_eq!(g.object_view(card).zone, Zone::Exile);
    }
    assert_eq!(g.object_view(hand[2]).zone, Zone::Hand);
    for pick in ["Bear Cub", "Forest", "Bonesplitter", "Holy Strength"] {
        let mut g = scenario(P);
        let other = [0; 3].map(|_| put(&mut g, P, "Shock", Zone::Library));
        let card = put(&mut g, P, pick, Zone::Library);
        let vessel = play(&mut g, "Vessel of Nascency", None);
        announce_activation(&mut g, vessel, 0);
        pay(&mut g);
        crate::flows::checkpoint(&mut g, Action::SelectLibrary { card });
        let view = g.observe(P).library_selection.unwrap();
        assert!(view.public);
        assert_eq!(view.remaining.len(), 4);
        reject(&mut g, Action::SelectLibrary { card: other[1] });
        apply_raw_and_index(&mut g, Action::SelectLibrary { card });
        if g.legal_actions().contains(&Action::FinishLibrarySelection) {
            act(&mut g, Action::FinishLibrarySelection);
        }
        settle(&mut g);
        assert_eq!(g.object_view(card).zone, Zone::Hand);
        for id in other {
            assert_eq!(g.object_view(id).zone, Zone::Graveyard);
        }
    }
}

#[test]
fn basic_land_search_and_blocker_boost_have_distinct_activation_windows() {
    let mut g = scenario(P);
    let island = put(&mut g, P, "Island", Zone::Library);
    let invalid = put(&mut g, P, "Simic Guildgate", Zone::Library);
    let map = play(&mut g, "Renegade Map", None);
    assert!(g.object_view(map).tapped);
    reject(
        &mut g,
        Action::AnnounceActivate {
            card: map,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    g.untap_active_player();
    announce_activation(&mut g, map, 0);
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    crate::flows::checkpoint(&mut g, Action::ChooseSearch { card: island });
    reject(&mut g, Action::ChooseSearch { card: invalid });
    act(&mut g, Action::ChooseSearch { card: island });
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(&mut g, Action::FinishSearch);
    }
    settle(&mut g);
    assert_eq!(g.object_view(island).zone, Zone::Hand);
    assert_eq!(g.object_view(map).zone, Zone::Graveyard);
    let fortress = play(&mut g, "Elven Fortress", None);
    let attacker = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let blocker = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    reject(
        &mut g,
        Action::AnnounceActivate {
            card: fortress,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    crate::flows::attack(&mut g, attacker);
    crate::flows::advance(&mut g, |g| g.state.pending == Pending::Blockers);
    act(&mut g, Action::Block { attacker, blocker });
    act(&mut g, Action::FinishBlockers);
    g.state.players[0].mana = [0, 0, 0, 0, 1, 1];
    announce_activation(&mut g, fortress, 0);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(attacker),
        },
    );
    choose_targets(&mut g, &[Target::Card(blocker)]);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, blocker), (2, 3));
}

#[test]
fn madness_casts_an_aura_and_a_creature_from_discard() {
    for name in ["Senseless Rage", "Skophos Reaver"] {
        let mut g = scenario(P);
        let outlet = put(&mut g, P, "Putrid Imp", Zone::Battlefield);
        let unit = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let id = put(&mut g, P, name, Zone::Hand);
        announce_activation(&mut g, outlet, 0);
        super::permanents2::finish_cost(&mut g, id);
        assert_eq!(g.object_view(id).zone, Zone::Exile);
        let payment = [0, 0, 0, 1, 0, 1];
        g.state.players[0].mana = payment;
        let object = g.object_ref(id);
        choose_when_ready(
            &mut g,
            Action::CastExiledDuringResolution {
                object,
                face: CastFace::Normal,
            },
        );
        if name == "Senseless Rage" {
            choose_targets(&mut g, &[Target::Card(unit)]);
        }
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
        if name == "Senseless Rage" {
            assert_eq!(stats(&g, unit), (4, 4));
        } else {
            assert_eq!(stats(&g, id), (4, 3));
            g.state.active = Q;
            assert_eq!(stats(&g, id), (2, 3));
        }
    }
}

fn pay_with(g: &mut Game, card: CardId) {
    let object = g.object_ref(card);
    apply_raw_and_index(g, Action::ChooseAdditionalCost { object });
    choose(g, |a| matches!(a, Action::PayResolutionMana { .. }));
    settle(g);
}
#[test]
fn triggered_payments_may_spend_specified_objects() {
    let mut g = scenario(P);
    let fodder = put(&mut g, P, "Island", Zone::Hand);
    let vehicle = put(&mut g, P, "Big Wheel", Zone::Hand);
    cast(&mut g, vehicle, None);
    crate::flows::checkpoint(&mut g, Action::DeclineEffectPayment);
    let mut declined = g.clone();
    act(&mut declined, Action::DeclineEffectPayment);
    settle(&mut declined);
    assert_eq!(declined.state.players[0].cards_drawn_this_turn, 0);
    apply_raw_and_index(&mut g, Action::Discard { card: fodder });
    settle(&mut g);
    assert_eq!(g.object_view(fodder).zone, Zone::Graveyard);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    let unit = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    announce_activation(&mut g, vehicle, 0);
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    reject(&mut g, Action::FinishCrew);
    let object = g.object_ref(unit);
    act(&mut g, Action::ChooseCrewer { object });
    act(&mut g, Action::FinishCrew);
    settle(&mut g);
    assert!(g.object_view(unit).tapped);
    assert_eq!(stats(&g, vehicle), (4, 4));
    assert!(g.keywords(vehicle).contains(Keywords::TRAMPLE));
    let mut g = scenario(P);
    let unit = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let aura = play(&mut g, "Flamespeaker's Will", Some(Target::Card(unit)));
    assert_eq!(stats(&g, unit), (3, 3));
    let victim = put(&mut g, Q, "Bonesplitter", Zone::Battlefield);
    crate::flows::attack(&mut g, unit);
    crate::flows::advance(&mut g, |g| g.state.step == Step::CombatDamage);
    choose_targets(&mut g, &[Target::Card(victim)]);
    crate::flows::checkpoint(&mut g, Action::DeclineResolutionMana);
    let object = g.object_ref(unit);
    reject(&mut g, Action::ChooseAdditionalCost { object });
    pay_with(&mut g, aura);
    assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
    assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(stats(&g, unit), (2, 2));
}

#[test]
fn artifact_deaths_pay_the_controller_only_for_qualifying_permanents() {
    let mut g = scenario(P);
    let mine = put(&mut g, P, "Bone Saw", Zone::Battlefield);
    let theirs = put(&mut g, Q, "Bonesplitter", Zone::Battlefield);
    play(&mut g, "Viridian Harvest", Some(Target::Card(theirs)));
    play(&mut g, "Tablet of Epityr", None);
    let spell = put(&mut g, P, "Disenchant", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(mine)));
    choose_when_ready(
        &mut g,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 1],
        },
    );
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 21);
    resolve_on(&mut g, "Disenchant", theirs);
    assert_eq!(g.state.players[0].life, 27);
    assert_eq!(g.state.players[1].life, 20);
}

#[test]
fn equipment_can_attach_to_a_new_artificer_and_auras_grant_color_choice() {
    let mut g = scenario(P);
    let gear = play(&mut g, "Inventor's Goggles", None);
    let ally = play(&mut g, "Bear Cub", None);
    assert_eq!(g.object_view(gear).attached_to, None);
    let smith = put(&mut g, P, "Etherium Sculptor", Zone::Hand);
    cast(&mut g, smith, None);
    choose_when_ready(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    assert_eq!(g.object_view(gear).attached_to, Some(g.object_ref(smith)));
    assert_eq!(stats(&g, smith), (2, 4));
    activate(&mut g, gear, 0, Some(Target::Card(ally)));
    assert_eq!(stats(&g, ally), (3, 4));
    assert_eq!(stats(&g, smith), (1, 2));
    let aura = play(&mut g, "Sisay's Ingenuity", Some(Target::Card(ally)));
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    let grantor = g.object_ref(aura);
    act(
        &mut g,
        Action::AnnounceAttachedAbility {
            grantor,
            ability: 0,
        },
    );
    choose_targets(&mut g, &[Target::Card(smith)]);
    pay(&mut g);
    choose_when_ready(
        &mut g,
        Action::ChooseResolutionColor {
            color: ChoiceColor::Black,
        },
    );
    settle(&mut g);
    assert_eq!(g.object_view(smith).colors, 4);
    g.finish_cleanup();
    assert_eq!(g.object_view(smith).colors, 2);
}

#[test]
fn cascade_casts_a_lesser_spell_before_the_enchantment_resolves() {
    let mut g = scenario(P);
    let unit = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let other = put(&mut g, Q, "Squire", Zone::Battlefield);
    let found = put(&mut g, P, "Bear Cub", Zone::Library);
    let skipped = put(&mut g, P, "Island", Zone::Library);
    let source = put(&mut g, P, "Stormcaller's Boon", Zone::Hand);
    cast(&mut g, source, None);
    crate::flows::checkpoint(&mut g, Action::FinishResolutionCasts);
    assert_eq!(g.object_view(skipped).zone, Zone::Exile);
    assert_eq!(g.object_view(found).zone, Zone::Exile);
    let object = g.object_ref(found);
    apply_raw_and_index(
        &mut g,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    if g.legal_actions().contains(&Action::FinishResolutionCasts) {
        act(&mut g, Action::FinishResolutionCasts);
    }
    settle(&mut g);
    assert!(g.on_battlefield(found) && g.on_battlefield(source));
    assert_eq!(g.state.players[0].library.first(), Some(&skipped));
    activate(&mut g, source, 0, None);
    assert_eq!(g.object_view(source).zone, Zone::Graveyard);
    for id in [unit, found] {
        assert!(g.keywords(id).contains(Keywords::FLYING));
    }
    assert_eq!(g.keywords(other), Keywords::NONE);
    g.finish_cleanup();
    assert_eq!(g.keywords(found), Keywords::NONE);
}

#[test]
fn attachment_payers_can_decline_and_let_the_penalty_happen() {
    for name in ["Power Taint", "Rhystic Deluge", "Morgul-Knife Wound"] {
        let mut g = scenario(P);
        let life = name == "Morgul-Knife Wound";
        let unit = put(
            &mut g,
            Q,
            if name == "Power Taint" {
                "Goblin War Drums"
            } else {
                "Hill Giant"
            },
            Zone::Battlefield,
        );
        if name == "Rhystic Deluge" {
            let source = play(&mut g, name, None);
            announce_activation(&mut g, source, 0);
            choose_targets(&mut g, &[Target::Card(unit)]);
            pay(&mut g);
        } else {
            if !life {
                let mut copy = g.clone();
                let card = put(&mut copy, P, name, Zone::Hand);
                activate(&mut copy, card, 0, None);
                assert_eq!(copy.object_view(card).zone, Zone::Graveyard);
                assert_eq!(copy.state.players[0].cards_drawn_this_turn, 1);
            }
            play(&mut g, name, Some(Target::Card(unit)));
            if life {
                assert_eq!(stats(&g, unit), (0, 3));
            }
            crate::flows::start_step(&mut g, Step::Upkeep);
            settle(&mut g);
            g.state.active = Q;
            crate::flows::start_step(&mut g, Step::Upkeep);
        }
        let decline = if life {
            Action::DeclineResolutionLife
        } else {
            Action::DeclineResolutionMana
        };
        assert!(!g.state.stack.is_empty(), "{name} did not trigger");
        super::keywords::pass_pair(&mut g);
        assert!(
            g.legal_actions().contains(&decline),
            "{name} expected an optional payment, found {:?}",
            g.state.pending
        );
        assert_eq!(g.actor(), Some(Q));
        let mut paid = g.clone();
        let mana = if name == "Power Taint" { 2 } else { 1 };
        apply_raw_and_index(
            &mut paid,
            if life {
                Action::PayResolutionLife
            } else {
                Action::PayResolutionMana {
                    payment: [0, 0, 0, 0, 0, mana],
                }
            },
        );
        settle(&mut paid);
        assert!(paid.on_battlefield(unit) && !paid.object_view(unit).tapped);
        assert_eq!(paid.state.players[1].life, if life { 18 } else { 20 });
        act(&mut g, decline);
        settle(&mut g);
        match name {
            "Power Taint" => assert_eq!(g.state.players[1].life, 18),
            "Rhystic Deluge" => assert!(g.object_view(unit).tapped),
            _ => {
                assert_eq!(g.object_view(unit).zone, Zone::Exile);
                assert_eq!(g.state.players[1].life, 20);
            }
        }
    }
}

#[test]
fn attacking_and_blocking_have_distinct_damage_consequences() {
    let mut g = scenario(P);
    let attacker = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let blocker = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    play(&mut g, "Demonic Torment", Some(Target::Card(blocker)));
    assert!(g.combat_restricted(blocker, true) && !g.combat_restricted(blocker, false));
    crate::flows::attack(&mut g, attacker);
    crate::flows::advance(&mut g, |g| g.state.pending == Pending::Blockers);
    act(&mut g, Action::Block { attacker, blocker });
    act(&mut g, Action::FinishBlockers);
    crate::flows::advance(&mut g, |g| g.state.step == Step::CombatDamage);
    settle(&mut g);
    assert_eq!(g.object_view(blocker).zone, Zone::Graveyard);
    assert!(g.on_battlefield(attacker));
    assert_eq!(g.object_view(attacker).damage, 0);
    let mut g = scenario(P);
    let unit = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let own = put(&mut g, P, "Bonesplitter", Zone::Battlefield);
    let other = put(&mut g, Q, "Bonesplitter", Zone::Battlefield);
    let aura = play(&mut g, "Latulla's Orders", Some(Target::Card(unit)));
    assert!(g.keywords(aura).contains(Keywords::FLASH));
    crate::flows::attack(&mut g, unit);
    crate::flows::advance(&mut g, |g| g.state.step == Step::CombatDamage);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(own),
        },
    );
    choose_targets(&mut g, &[Target::Card(other)]);
    choose_when_ready(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    assert_eq!(g.object_view(other).zone, Zone::Graveyard);
    assert!(g.on_battlefield(own));
}

#[test]
fn creature_count_aura_supports_both_cycling_payments() {
    let mut g = scenario(P);
    let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let other = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let card = put(&mut g, P, "Sigil of the Nayan Gods", Zone::Hand);
    for payment in [[1, 0, 0, 0, 0, 0], [0, 0, 0, 0, 1, 0]] {
        let mut copy = g.clone();
        copy.state.players[0].mana = payment;
        announce_activation(&mut copy, card, 0);
        if copy
            .legal_actions()
            .iter()
            .any(|a| matches!(a, Action::ChooseActivationCost { .. }))
        {
            choose(&mut copy, |a| {
                matches!(a, Action::ChooseActivationCost { .. })
            });
        }
        act(&mut copy, Action::PayCosts { payment });
        settle(&mut copy);
        assert_eq!(copy.object_view(card).zone, Zone::Graveyard);
        assert_eq!(copy.state.players[0].cards_drawn_this_turn, 1);
    }
    cast(&mut g, card, Some(Target::Card(other)));
    settle(&mut g);
    assert_eq!(stats(&g, other), (3, 3));
    g.move_object(ally, Zone::Exile);
    assert_eq!(stats(&g, other), (2, 2));
}

#[test]
fn a_token_is_required_at_entry_and_resolution() {
    let mut g = scenario(P);
    let unit = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let mut plain = g.clone();
    play(&mut plain, "So Shiny", Some(Target::Card(unit)));
    assert!(!plain.object_view(unit).tapped);
    play(&mut g, "Prized Statue", None);
    let token = crate::flows::tokens(&g, P, Card(5302))[0];
    let aura = put(&mut g, P, "So Shiny", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(unit)));
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let mut lost = g.clone();
    lost.move_object(token, Zone::Exile);
    settle(&mut lost);
    assert!(!lost.object_view(unit).tapped);
    let cards: Vec<_> = g.state.players[0]
        .library
        .iter()
        .rev()
        .take(2)
        .copied()
        .collect();
    for card in cards {
        choose_when_ready(
            &mut g,
            Action::ArrangeLibrary {
                card,
                destination: LibraryDestination::Bottom,
            },
        );
    }
    settle(&mut g);
    assert!(g.object_view(unit).tapped);
    g.untap_active_player();
    assert!(g.object_view(unit).tapped);
}
