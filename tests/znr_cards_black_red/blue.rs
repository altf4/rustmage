use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

pub(super) fn pass_pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

pub(super) fn until(g: &mut Game, ready: impl Fn(&Game) -> bool) {
    for _ in 0..48 {
        if ready(g) {
            return;
        }
        match g.state.pending {
            Pending::Priority => act(g, Action::Pass),
            Pending::OrderTriggers { .. } => {
                choose(g, |action| matches!(action, Action::PutTrigger { .. }))
            }
            _ => panic!("unexpected choice {:?}", g.state.pending),
        }
    }
    panic!("scenario did not reach the expected choice");
}

pub(super) fn kicked(g: &mut Game, card: CardId, kick: bool, target: Option<Target>) {
    act(g, Action::AnnounceCast { card });
    act(g, Action::ChooseKicker { pay: kick });
    if let Some(target) = target {
        act(g, Action::ChooseTarget { target });
    }
    pay(g);
}

pub(super) fn keyword(g: &Game, card: CardId, keyword: Keywords) -> bool {
    g.object_view(card).keywords.contains(keyword)
}

fn in_hand(g: &Game, owner: Player) -> usize {
    g.state
        .objects
        .iter()
        .filter(|object| object.owner == owner && object.zone == Zone::Hand)
        .count()
}

pub(super) fn tap_land(g: &mut Game, card: CardId, color: usize) {
    g.state.players[P.index()].mana = [0; 6];
    let tap = Action::TapMana { card };
    if g.legal_actions().contains(&tap) {
        act(g, tap);
    } else {
        act(
            g,
            Action::AnnounceActivate {
                card,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
    }
    if g.legal_actions()
        .iter()
        .any(|action| matches!(action, Action::PayCosts { .. }))
    {
        pay(g);
    }
    assert!(g.object_view(card).tapped);
    assert_eq!(g.state.players[P.index()].mana[color], 1);
}

#[test]
fn trapfinder_uses_actual_other_role_entries_and_grants_draw_only_to_a_full_party() {
    let mut g = scenario(P);
    let trapfinder = put(&mut g, P, "Nimble Trapfinder", Zone::Hand);
    cast(&mut g, trapfinder, None);
    settle(&mut g);
    assert!(!keyword(&g, trapfinder, Keywords::CANT_BE_BLOCKED));
    let cleric = put(&mut g, P, "Dawnbringer Cleric", Zone::Battlefield);
    let warrior = put(&mut g, P, "Beskir Shieldmate", Zone::Battlefield);
    let wizard = put(&mut g, P, "Academy Loremaster", Zone::Hand);
    cast(&mut g, wizard, None);
    settle(&mut g);
    assert!(keyword(&g, trapfinder, Keywords::CANT_BE_BLOCKED));
    g.state.objects[trapfinder as usize].summoning_sick = false;

    let mut three_roles = g.clone();
    three_roles.move_object(warrior, Zone::Exile);
    until(&mut three_roles, |g| {
        matches!(g.state.pending, Pending::Attackers)
    });
    assert!(keyword(&three_roles, trapfinder, Keywords::CANT_BE_BLOCKED));

    until(&mut g, |g| matches!(g.state.pending, Pending::Attackers));
    let old_hand = in_hand(&g, P);
    act(&mut g, Action::Attack { card: trapfinder });
    act(&mut g, Action::Attack { card: cleric });
    act(&mut g, Action::FinishAttackers);
    until(&mut g, |g| matches!(g.state.pending, Pending::Blockers));
    act(&mut g, Action::FinishBlockers);
    until(&mut g, |g| in_hand(g, P) == old_hand + 2);
    assert_eq!(g.state.players[Q.index()].life, 17);
}

#[test]
fn riptide_and_roost_distinguish_kicked_entry_kicked_cast_and_an_ordinary_spell() {
    for roost_kicked in [false, true] {
        let mut g = scenario(P);
        let riptide = put(&mut g, P, "Risen Riptide", Zone::Battlefield);
        let roost = put(&mut g, P, "Roost of Drakes", Zone::Hand);
        let drakes = |g: &Game| {
            g.observe(P)
                .objects
                .iter()
                .filter(|object| {
                    object.is_token()
                        && object.zone == Zone::Battlefield
                        && object.has_subtype("Drake")
                })
                .map(|object| object.id)
                .collect::<Vec<_>>()
        };
        kicked(&mut g, roost, roost_kicked, None);
        settle(&mut g);
        assert_eq!(drakes(&g).len(), usize::from(roost_kicked));
        assert_eq!(stats(&g, riptide), (if roost_kicked { 5 } else { 0 }, 5));

        let ordinary = put(&mut g, P, "Shell Shield", Zone::Hand);
        kicked(&mut g, ordinary, false, Some(Target::Card(riptide)));
        settle(&mut g);
        assert_eq!(drakes(&g).len(), usize::from(roost_kicked));
        assert_eq!(stats(&g, riptide).1, 8);
        assert!(!keyword(&g, riptide, Keywords::HEXPROOF));

        let paid_shield = put(&mut g, P, "Shell Shield", Zone::Hand);
        let enemy = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
        act(&mut g, Action::AnnounceCast { card: paid_shield });
        act(&mut g, Action::ChooseKicker { pay: true });
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(enemy),
            },
        );
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(riptide),
            },
        );
        pay(&mut g);
        until(&mut g, |g| {
            in_hand(g, P) == 0 && g.state.stack.is_empty() && g.state.resolving.is_none()
        });
        assert_eq!(drakes(&g).len(), 1 + usize::from(roost_kicked));
        assert_eq!(stats(&g, riptide), (5, 11));
        assert!(keyword(&g, riptide, Keywords::HEXPROOF));
        for drake in drakes(&g) {
            assert_eq!(stats(&g, drake), (2, 2));
            assert!(keyword(&g, drake, Keywords::FLYING));
        }
    }
}

#[test]
fn own_landfall_mills_the_opponent_lets_the_squid_attack_and_protects_the_wurm() {
    for active in [P, Q] {
        let mut g = scenario(active);
        let crab = put(&mut g, P, "Ruin Crab", Zone::Battlefield);
        let squid = put(&mut g, P, "Skyclave Squid", Zone::Battlefield);
        let wurm = put(&mut g, P, "Dreadwurm", Zone::Battlefield);
        let land = put(&mut g, active, "Island", Zone::Hand);
        act(&mut g, Action::PlayLand { card: land });
        until(&mut g, |g| {
            matches!(g.state.pending, Pending::Priority) && g.state.stack.is_empty()
        });
        assert_eq!(
            g.state.players[Q.index()].library.len(),
            if active == P { 5 } else { 8 }
        );
        assert_eq!(g.state.players[P.index()].library.len(), 8);
        assert_eq!(stats(&g, crab), (0, 3));
        assert_eq!(keyword(&g, wurm, Keywords::INDESTRUCTIBLE), active == P);
        assert!(keyword(&g, squid, Keywords::DEFENDER));
        if active == P {
            until(&mut g, |g| matches!(g.state.pending, Pending::Attackers));
            assert!(g.legal_actions().contains(&Action::Attack { card: squid }));
        }
    }

    let mut no_land = scenario(P);
    let squid = put(&mut no_land, P, "Skyclave Squid", Zone::Battlefield);
    until(&mut no_land, |g| {
        matches!(g.state.pending, Pending::Attackers)
    });
    reject(&mut no_land, Action::Attack { card: squid });
}

#[test]
fn restoration_draws_for_the_remaining_hand_and_its_land_pays_life_or_enters_tapped() {
    let mut g = scenario(P);
    let front = put(&mut g, P, "Sea Gate Restoration", Zone::Hand);
    for name in ["Island", "Swamp"] {
        put(&mut g, P, name, Zone::Hand);
    }
    let mut spell = g.clone();
    cast(&mut spell, front, None);
    settle(&mut spell);
    assert_eq!(in_hand(&spell, P), 5);
    let own = spell.observe(P);
    assert!(own.players[P.index()].no_maximum_hand_size);
    assert!(!own.players[Q.index()].no_maximum_hand_size);

    act(&mut g, Action::PlayLandBack { card: front });
    let mut tapped = g.clone();
    act(&mut tapped, Action::ChooseEntryLife { pay: false });
    assert_eq!(tapped.object_view(front).card.name(), "Sea Gate, Reborn");
    assert_eq!(tapped.state.players[P.index()].life, 20);
    assert!(tapped.object_view(front).tapped);
    act(&mut g, Action::ChooseEntryLife { pay: true });
    assert_eq!(g.state.players[P.index()].life, 17);
    assert!(!g.object_view(front).tapped);
    tap_land(&mut g, front, 1);
}

#[test]
fn stormcaller_copies_only_the_next_eligible_cast_and_retains_kicked_copy_count() {
    for paid in [false, true] {
        let mut g = scenario(P);
        let wizard = put(&mut g, P, "Sea Gate Stormcaller", Zone::Hand);
        kicked(&mut g, wizard, paid, None);
        settle(&mut g);
        let expensive = put(&mut g, P, "Divination", Zone::Hand);
        cast(&mut g, expensive, None);
        assert_eq!(g.state.stack.len(), 1);
        settle(&mut g);

        let bolt = put(&mut g, P, "Shock", Zone::Hand);
        cast(&mut g, bolt, Some(Target::Player(Q)));
        assert_eq!(g.state.stack.len(), 2);
        pass_pair(&mut g);
        for _ in 0..(if paid { 2 } else { 1 }) {
            act(
                &mut g,
                Action::SetStackTarget {
                    index: 0,
                    target: Target::Player(P),
                },
            );
            act(&mut g, Action::FinishStackTargets);
        }
        assert_eq!(
            g.state.stack.iter().filter(|spell| spell.is_copy).count(),
            if paid { 2 } else { 1 }
        );
        settle(&mut g);
        assert_eq!(g.state.players[P.index()].life, if paid { 16 } else { 18 });
        assert_eq!(g.state.players[Q.index()].life, 18);
        let next = put(&mut g, P, "Shock", Zone::Hand);
        cast(&mut g, next, Some(Target::Player(Q)));
        assert_eq!(g.state.stack.len(), 1);
    }
}

#[test]
fn stalker_spends_the_party_discount_and_still_needs_blue() {
    let mut g = scenario(P);
    let stalker = put(&mut g, P, "Seafloor Stalker", Zone::Battlefield);
    put(&mut g, P, "Dawnbringer Cleric", Zone::Battlefield);
    put(&mut g, P, "Beskir Shieldmate", Zone::Battlefield);
    let activation = Action::AnnounceActivate {
        card: stalker,
        ability: 0,
        counter_payment: Counters::default(),
    };
    g.state.players[P.index()].mana = [0, 0, 0, 0, 0, 2];
    reject(&mut g, activation.clone());
    g.state.players[P.index()].mana = [0, 1, 0, 0, 0, 1];
    act(&mut g, activation);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    assert_eq!(stats(&g, stalker), (3, 3));
    assert!(keyword(&g, stalker, Keywords::CANT_BE_BLOCKED));
}

#[test]
fn vision_filters_the_private_look_and_plunder_takes_three_from_party_plus_three() {
    let mut g = scenario(P);
    let vision = put(&mut g, P, "Silundi Vision", Zone::Hand);
    let choice = put(&mut g, P, "Shock", Zone::Library);
    let forest = put(&mut g, P, "Forest", Zone::Library);
    cast(&mut g, vision, None);
    pass_pair(&mut g);
    assert!(g.observe(Q).library_selection.is_none());
    reject(&mut g, Action::SelectLibrary { card: forest });
    act(&mut g, Action::SelectLibrary { card: choice });
    if g.legal_actions().contains(&Action::FinishLibrarySelection) {
        act(&mut g, Action::FinishLibrarySelection);
    }
    settle(&mut g);
    assert_eq!(g.object_view(choice).zone, Zone::Hand);
    assert_eq!(g.object_view(forest).zone, Zone::Library);

    let mut g = scenario(P);
    put(&mut g, P, "Dawnbringer Cleric", Zone::Battlefield);
    put(&mut g, P, "Beskir Shieldmate", Zone::Battlefield);
    let plunder = put(&mut g, P, "Skyclave Plunder", Zone::Hand);
    cast(&mut g, plunder, None);
    pass_pair(&mut g);
    let choices = g.observe(P).library_selection.unwrap().candidates;
    assert_eq!(choices.len(), 5);
    assert!(g.observe(Q).library_selection.is_none());
    reject(&mut g, Action::FinishLibrarySelection);
    for card in choices.into_iter().skip(2) {
        act(&mut g, Action::SelectLibrary { card: card.card });
    }
    if g.legal_actions().contains(&Action::FinishLibrarySelection) {
        act(&mut g, Action::FinishLibrarySelection);
    }
    settle(&mut g);
    assert_eq!(in_hand(&g, P), 3);
    assert_eq!(g.state.players[P.index()].library.len(), 5);
}

#[test]
fn silundi_and_umara_land_faces_enter_tapped_then_produce_blue() {
    for (front, back) in [
        ("Silundi Vision", "Silundi Isle"),
        ("Umara Wizard", "Umara Skyfalls"),
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, front, Zone::Hand);
        act(&mut g, Action::PlayLandBack { card });
        assert_eq!(g.object_view(card).card.name(), back);
        assert!(g.object_view(card).tapped);
        g.state.objects[card as usize].tapped = false;
        tap_land(&mut g, card, 1);
    }
}

#[test]
fn infiltrator_taps_only_another_own_rogue_and_draws_on_combat_damage() {
    let mut g = scenario(P);
    let infiltrator = put(&mut g, P, "Sure-Footed Infiltrator", Zone::Battlefield);
    let other = put(&mut g, P, "Brinebarrow Intruder", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Brinebarrow Intruder", Zone::Battlefield);
    let wrong = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    act(
        &mut g,
        Action::AnnounceActivate {
            card: infiltrator,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    for card in [infiltrator, enemy, wrong] {
        let object = g.object_ref(card);
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    let object = g.object_ref(other);
    act(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    settle(&mut g);
    assert!(g.object_view(other).tapped);
    assert!(keyword(&g, infiltrator, Keywords::CANT_BE_BLOCKED));
    until(&mut g, |g| matches!(g.state.pending, Pending::Attackers));
    act(&mut g, Action::Attack { card: infiltrator });
    act(&mut g, Action::FinishAttackers);
    until(&mut g, |g| matches!(g.state.pending, Pending::Blockers));
    act(&mut g, Action::FinishBlockers);
    until(&mut g, |g| in_hand(g, P) == 1);
    assert_eq!(g.state.players[Q.index()].life, 18);
}

#[test]
fn roilmage_gets_only_own_instant_or_sorcery_on_kicked_entry() {
    let mut g = scenario(P);
    let mage = put(&mut g, P, "Tazeem Roilmage", Zone::Hand);
    let own = put(&mut g, P, "Shock", Zone::Graveyard);
    let enemy = put(&mut g, Q, "Shock", Zone::Graveyard);
    let creature = put(&mut g, P, "Grizzly Bears", Zone::Graveyard);
    let mut plain = g.clone();
    kicked(&mut plain, mage, false, None);
    settle(&mut plain);
    assert_eq!(plain.object_view(own).zone, Zone::Graveyard);
    kicked(&mut g, mage, true, None);
    pass_pair(&mut g);
    for bad in [enemy, creature] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(bad),
            },
        );
    }
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(own),
        },
    );
    settle(&mut g);
    assert_eq!(g.object_view(own).zone, Zone::Hand);
}

#[test]
fn skydiver_has_positive_x_and_steals_and_attaches_only_the_affordable_artifact() {
    let mut g = scenario(P);
    let skydiver = put(&mut g, P, "Thieving Skydiver", Zone::Hand);
    let dagger = put(&mut g, Q, "Spare Dagger", Zone::Battlefield);
    let bow = put(&mut g, Q, "Short Bow", Zone::Battlefield);
    act(&mut g, Action::AnnounceCast { card: skydiver });
    act(&mut g, Action::ChooseKicker { pay: true });
    reject(&mut g, Action::ChooseX { value: 0 });
    act(&mut g, Action::ChooseX { value: 1 });
    pay(&mut g);
    pass_pair(&mut g);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(bow),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(dagger),
        },
    );
    settle(&mut g);
    assert!(keyword(&g, skydiver, Keywords::FLYING));
    assert_eq!(g.object_view(dagger).controller, P);
    assert_eq!(
        g.object_view(dagger).attached_to,
        Some(g.object_ref(skydiver))
    );
    g.move_object(skydiver, Zone::Exile);
    assert_eq!(g.object_view(dagger).controller, P);
    assert_eq!(g.object_view(bow).controller, Q);
}

#[test]
fn umara_and_windrider_observe_wizard_and_spell_casts_once_each() {
    for (name, target, matches) in [
        ("Grizzly Bears", false, false),
        ("Academy Loremaster", false, true),
        ("Shock", true, true),
    ] {
        let mut g = scenario(P);
        let umara = put(&mut g, P, "Umara Wizard", Zone::Battlefield);
        let windrider = put(&mut g, P, "Windrider Wizard", Zone::Battlefield);
        let discard = put(&mut g, P, "Plains", Zone::Hand);
        let cast_card = put(&mut g, P, name, Zone::Hand);
        assert!(keyword(&g, windrider, Keywords::FLYING));
        cast(&mut g, cast_card, target.then_some(Target::Player(Q)));
        if matches {
            let optional = Action::ChooseOptional { accept: true };
            until(&mut g, |g| g.legal_actions().contains(&optional));
            let mut decline = g.clone();
            act(&mut decline, Action::ChooseOptional { accept: false });
            until(&mut decline, |g| {
                g.state.stack.is_empty() && g.state.resolving.is_none()
            });
            assert_eq!(decline.state.players[P.index()].library.len(), 8);
            act(&mut g, optional);
            act(&mut g, Action::Discard { card: discard });
        }
        until(&mut g, |g| {
            g.state.stack.is_empty() && g.state.resolving.is_none()
        });
        assert_eq!(keyword(&g, umara, Keywords::FLYING), matches);
        assert_eq!(
            g.state.players[P.index()].library.len(),
            if matches { 7 } else { 8 }
        );
        assert_eq!(
            g.object_view(discard).zone,
            if matches { Zone::Graveyard } else { Zone::Hand }
        );
    }
}

#[test]
fn duelist_flashes_on_the_opponents_turn_then_can_mill_either_controller_or_decline() {
    for owner in [None, Some(P), Some(Q)] {
        let mut g = scenario(Q);
        act(&mut g, Action::Pass);
        let duelist = put(&mut g, P, "Zulaport Duelist", Zone::Hand);
        let creature = put(
            &mut g,
            owner.unwrap_or(Q),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        cast(&mut g, duelist, None);
        pass_pair(&mut g);
        let action = owner.map_or(Action::FinishTargets, |_| Action::ChooseTarget {
            target: Target::Card(creature),
        });
        act(&mut g, action);
        if g.legal_actions().contains(&Action::FinishTargets) {
            act(&mut g, Action::FinishTargets);
        }
        settle(&mut g);
        assert_eq!(stats(&g, creature).0, if owner.is_some() { 0 } else { 2 });
        assert_eq!(
            g.state.players[P.index()].library.len(),
            if owner == Some(P) { 6 } else { 8 }
        );
        assert_eq!(
            g.state.players[Q.index()].library.len(),
            if owner == Some(Q) { 6 } else { 8 }
        );
    }
}

#[test]
fn skulker_requires_another_own_rogue_and_gloomhunter_requires_a_paid_kick() {
    let mut g = scenario(P);
    let skulker = put(&mut g, P, "Expedition Skulker", Zone::Battlefield);
    put(&mut g, Q, "Brinebarrow Intruder", Zone::Battlefield);
    assert!(!keyword(&g, skulker, Keywords::DEATHTOUCH));
    let rogue = put(&mut g, P, "Brinebarrow Intruder", Zone::Battlefield);
    assert!(keyword(&g, skulker, Keywords::DEATHTOUCH));
    g.move_object(rogue, Zone::Exile);
    assert!(!keyword(&g, skulker, Keywords::DEATHTOUCH));
    for paid in [false, true] {
        let mut branch = g.clone();
        let bat = put(&mut branch, P, "Ghastly Gloomhunter", Zone::Hand);
        kicked(&mut branch, bat, paid, None);
        settle(&mut branch);
        assert_eq!(stats(&branch, bat), if paid { (3, 3) } else { (1, 1) });
        assert!(keyword(
            &branch,
            bat,
            Keywords::FLYING.union(Keywords::LIFELINK)
        ));
    }
}

#[test]
fn mucklord_death_can_only_enlarge_a_creature_its_controller_controls() {
    let mut g = scenario(P);
    let crocodile = put(&mut g, P, "Guul Draz Mucklord", Zone::Battlefield);
    let own = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    let kill = put(&mut g, P, "Murder", Zone::Hand);
    cast(&mut g, kill, Some(Target::Card(crocodile)));
    pass_pair(&mut g);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(own),
        },
    );
    settle(&mut g);
    assert_eq!(g.counter_count(own, CounterKind::PlusOne), 1);
    assert_eq!(g.counter_count(enemy, CounterKind::PlusOne), 0);
}
