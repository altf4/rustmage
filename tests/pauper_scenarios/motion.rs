use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;

use super::keywords::pass_pair;
use crate::flows::{
    advance, apply_raw_and_index, attack, choose_targets, resolve, start_step, tokens,
};
const Q: Player = Player::P1;

#[test]
fn stealing_persists_only_until_cleanup() {
    for (name, power, keywords) in [
        (
            "Traitorous Blood",
            3,
            Keywords::HASTE.union(Keywords::TRAMPLE),
        ),
        ("Traitorous Instinct", 5, Keywords::HASTE),
        ("Hijack", 3, Keywords::HASTE),
        ("Wrangle", 3, Keywords::HASTE),
        ("Lose Calm", 3, Keywords::HASTE.union(Keywords::MENACE)),
    ] {
        let mut g = scenario(P);
        let target = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let big = put(&mut g, Q, "Shivan Dragon", Zone::Battlefield);
        g.state.objects[target as usize].tapped = true;
        let card = put(&mut g, P, name, Zone::Hand);
        act(&mut g, Action::AnnounceCast { card });
        if name == "Wrangle" {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(big),
                },
            );
        }
        choose_targets(&mut g, &[Target::Card(target)]);
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.object_view(target).controller, P, "{name}");
        assert!(!g.object_view(target).tapped);
        assert_eq!(stats(&g, target), (power, 3));
        assert_eq!(g.keywords(target), keywords);
        g.begin_step(Step::Cleanup);
        g.finish_cleanup();
        assert_eq!(g.object_view(target).controller, Q);
        assert_eq!(stats(&g, target), (3, 3));
        assert_eq!(g.keywords(target), Keywords::NONE);
    }
}

#[test]
fn blink_returns_a_new_object_and_keeps_its_printed_extras() {
    for name in [
        "Cloudshift",
        "Acrobatic Maneuver",
        "Blur",
        "Ephemerate",
        "Momentary Blink",
        "Spaceshift",
        "Turn to Mist",
    ] {
        let mut g = scenario(P);
        let owner = if matches!(name, "Spaceshift" | "Turn to Mist") {
            Q
        } else {
            P
        };
        let id = put(&mut g, owner, "Grizzly Bears", Zone::Battlefield);
        let old = g.object_ref(id);
        g.add_counter(id, CounterKind::PlusOne, 2);
        g.state.objects[id as usize].tapped = true;
        let card = put(&mut g, P, name, Zone::Hand);
        cast(&mut g, card, Some(Target::Card(id)));
        settle(&mut g);
        if name == "Turn to Mist" {
            assert_eq!(g.object_view(id).zone, Zone::Exile);
            start_step(&mut g, Step::End);
            resolve(&mut g);
        }
        assert_ne!(g.object_ref(id), old, "{name}");
        assert_eq!(g.object_view(id).zone, Zone::Battlefield);
        assert_eq!(g.object_view(id).controller, owner);
        assert!(!g.object_view(id).tapped);
        assert_eq!(
            g.counter_count(id, CounterKind::PlusOne),
            if name == "Spaceshift" { 1 } else { 0 }
        );
        assert_eq!(
            g.state.players[0].cards_drawn_this_turn,
            if matches!(name, "Blur" | "Acrobatic Maneuver") {
                1
            } else {
                0
            }
        );
        assert_eq!(
            g.object_view(card).zone,
            if name == "Ephemerate" {
                Zone::Exile
            } else {
                Zone::Graveyard
            }
        );
    }
}

#[test]
fn ghostly_flicker_requires_two_controlled_permanents() {
    let mut g = scenario(P);
    let mine = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let land = put(&mut g, P, "Forest", Zone::Battlefield);
    let other = put(&mut g, Q, "Forest", Zone::Battlefield);
    let old = [mine, land].map(|id| g.object_ref(id));
    let card = put(&mut g, P, "Ghostly Flicker", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card });
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(mine),
        },
    );
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(mine),
        },
    );
    choose_targets(&mut g, &[Target::Card(land)]);
    pay(&mut g);
    settle(&mut g);
    for o in old {
        assert_ne!(g.object_ref(o.card), o);
        assert_eq!(g.object_view(o.card).zone, Zone::Battlefield);
    }
}

#[test]
fn next_untap_restrictions_are_consumed_once() {
    for name in [
        "Crippling Chill",
        "Take into Custody",
        "Ojutai's Breath",
        "Press for Answers",
        "Will of the Naga",
        "Misstep",
        "Tranquilize",
    ] {
        let mut g = scenario(P);
        let first = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
        let second = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let card = put(&mut g, P, name, Zone::Hand);
        if name == "Misstep" {
            g.state.objects[first as usize].tapped = true;
            g.state.objects[second as usize].tapped = true;
            cast(&mut g, card, Some(Target::Player(Q)));
        } else if name == "Will of the Naga" {
            act(&mut g, Action::AnnounceCast { card });
            choose_targets(&mut g, &[Target::Card(first), Target::Card(second)]);
            pay(&mut g);
        } else {
            cast(&mut g, card, Some(Target::Card(first)));
        }
        settle(&mut g);
        assert!(g.object_view(first).tapped, "{name}");
        let both = matches!(name, "Misstep" | "Will of the Naga");
        assert_eq!(g.object_view(second).tapped, both);
        if name == "Tranquilize" {
            assert_eq!(g.counter_count(first, CounterKind::Stun), 3);
            continue;
        }
        if name == "Ojutai's Breath" {
            assert_eq!(g.object_view(card).zone, Zone::Exile);
        }
        if name == "Press for Answers" {
            assert_eq!(tokens(&g, P, Card::from_catalogue_id(5296)).len(), 1);
        }
        assert_eq!(
            g.state.players[0].cards_drawn_this_turn,
            if name == "Crippling Chill" { 1 } else { 0 }
        );
        g.state.active = Q;
        for expected in [true, false] {
            g.begin_step(Step::Untap);
            assert!(!g.untap_active_player());
            assert_eq!(g.object_view(first).tapped, expected, "{name}");
            assert_eq!(g.object_view(second).tapped, both && expected, "{name}");
        }
    }
}

#[test]
fn twitch_and_rejoinder_offer_one_optional_change_then_draw() {
    for prepared in [false, true] {
        for tapped in [false, true] {
            let mut g = scenario(P);
            let recipient = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
            g.state.objects[recipient as usize].tapped = tapped;
            let land = put(&mut g, Q, "Island", Zone::Battlefield);
            if prepared {
                let source = put(&mut g, P, "Elite Interceptor", Zone::Hand);
                cast(&mut g, source, None);
                settle(&mut g);
                let copy = g.observe(P).preparations[0].spell_copy;
                act(&mut g, Action::AnnounceExile { card: copy.card });
                reject(
                    &mut g,
                    Action::ChooseTarget {
                        target: Target::Card(land),
                    },
                );
                choose_targets(&mut g, &[Target::Card(recipient)]);
                pay(&mut g);
            } else {
                let card = put(&mut g, P, "Twitch", Zone::Hand);
                cast(&mut g, card, Some(Target::Card(recipient)));
            }
            pass_pair(&mut g);
            for accept in [false, true] {
                let mut branch = g.clone();
                apply_raw_and_index(&mut branch, Action::ChooseOptional { accept });
                assert_eq!(branch.state.pending, Pending::Priority);
                assert_eq!(branch.object_view(recipient).tapped, tapped != accept);
                assert_eq!(branch.state.players[P.index()].cards_drawn_this_turn, 1);
            }
        }
    }
}

#[test]
fn twitch_draws_without_an_impossible_choice_but_a_stun_counter_replaces_an_untap() {
    for locked in [true, false] {
        let mut g = scenario(P);
        let target = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        if locked {
            let aura = put(&mut g, P, "Blossombind", Zone::Hand);
            cast(&mut g, aura, Some(Target::Card(target)));
            resolve(&mut g);
        } else {
            g.state.objects[target as usize].tapped = true;
            g.add_counter(target, CounterKind::Stun, 1);
        }
        assert!(g.object_view(target).tapped);
        let spell = put(&mut g, P, "Twitch", Zone::Hand);
        cast(&mut g, spell, Some(Target::Card(target)));
        pass_pair(&mut g);
        if !locked {
            apply_raw_and_index(&mut g, Action::ChooseOptional { accept: true });
            assert_eq!(g.counter_count(target, CounterKind::Stun), 0);
        }
        assert_eq!(g.state.pending, Pending::Priority);
        assert!(g.object_view(target).tapped);
        assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 1);
    }
}

#[test]
fn snap_and_twitch_make_choices_at_resolution() {
    for name in ["Snap", "Twitch"] {
        let mut g = scenario(P);
        let target = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let land = put(&mut g, Q, "Island", Zone::Battlefield);
        let own = put(&mut g, P, "Plains", Zone::Battlefield);
        for id in [land, own] {
            g.state.objects[id as usize].tapped = true;
        }
        let card = put(&mut g, P, name, Zone::Hand);
        cast(&mut g, card, Some(Target::Card(target)));
        pass_pair(&mut g);
        if name == "Snap" {
            assert_eq!(g.object_view(target).zone, Zone::Hand);
            let object = g.object_ref(land);
            apply_raw_and_index(&mut g, Action::SelectLand { object });
            act(&mut g, Action::FinishLandSelection);
            assert!(!g.object_view(land).tapped);
            assert!(g.object_view(own).tapped);
        } else {
            act(&mut g, Action::ChooseOptional { accept: false });
            assert!(!g.object_view(target).tapped);
            assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
        }
        settle(&mut g);
    }
}

#[test]
fn creature_and_player_damage_shields_obey_the_turn_rule() {
    for name in [
        "Moment's Peace",
        "Respite",
        "Blunt the Assault",
        "Vine Snare",
        "Flaring Pain",
    ] {
        let mut g = scenario(P);
        let attacker = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
        let card = put(&mut g, P, name, Zone::Hand);
        attack(&mut g, attacker);
        g.state.players[0].mana = [8; 6];
        if name == "Flaring Pain" {
            let fog = put(&mut g, P, "Fog", Zone::Hand);
            cast(&mut g, fog, None);
            settle(&mut g);
        }
        cast(&mut g, card, None);
        settle(&mut g);
        advance(&mut g, |g| g.state.step == Step::CombatDamage);
        assert_eq!(
            g.state.players[0].life,
            match name {
                "Blunt the Assault" => 22,
                "Respite" => 21,
                _ => 20,
            }
        );
        assert_eq!(
            g.state.players[1].life,
            if name == "Flaring Pain" { 17 } else { 20 },
            "{name}"
        );
    }
    for name in ["Divine Light", "Safe Passage"] {
        let mut g = scenario(P);
        let mine = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let theirs = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let card = put(&mut g, P, name, Zone::Hand);
        cast(&mut g, card, None);
        settle(&mut g);
        for target in [Target::Card(mine), Target::Card(theirs), Target::Player(P)] {
            let shock = put(&mut g, P, "Shock", Zone::Hand);
            cast(&mut g, shock, Some(target));
            settle(&mut g);
        }
        assert_eq!(g.object_view(mine).damage, 0);
        assert_eq!(g.object_view(theirs).damage, 2);
        assert_eq!(
            g.state.players[0].life,
            if name == "Safe Passage" { 20 } else { 18 }
        );
    }
}

#[test]
fn targeted_combat_changes_and_damage_follow_the_actual_attack() {
    for name in [
        "Armed Response",
        "Dogpile",
        "Strength in Numbers",
        "Swift Justice",
    ] {
        let mut g = scenario(P);
        let first = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let second = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        put(&mut g, P, "Bone Saw", Zone::Battlefield);
        let card = put(&mut g, P, name, Zone::Hand);
        advance(&mut g, |g| g.state.pending == Pending::Attackers);
        for card in [first, second] {
            act(&mut g, Action::Attack { card });
        }
        act(&mut g, Action::FinishAttackers);
        g.state.players[0].mana = [8; 6];
        cast(&mut g, card, Some(Target::Card(first)));
        settle(&mut g);
        match name {
            "Armed Response" => assert_eq!(g.object_view(first).damage, 1),
            "Dogpile" => assert_eq!(g.object_view(first).damage, 2),
            "Strength in Numbers" => {
                assert_eq!(stats(&g, first), (5, 5));
                assert_eq!(g.keywords(first), Keywords::TRAMPLE);
            }
            _ => {
                assert_eq!(stats(&g, first), (4, 3));
                assert_eq!(
                    g.keywords(first),
                    Keywords::FIRST_STRIKE.union(Keywords::LIFELINK)
                );
            }
        }
    }
}

#[test]
fn sweepers_and_targeted_damage_preserve_the_source_and_recipient() {
    for name in [
        "Aftershock",
        "Devastate",
        "First Volley",
        "Blur of Blades",
        "Sulfurous Blast",
        "Fire of Orthanc",
    ] {
        let mut g = scenario(P);
        let mine = put(&mut g, P, "Scaled Wurm", Zone::Battlefield);
        let theirs = put(&mut g, Q, "Scaled Wurm", Zone::Battlefield);
        let land = put(&mut g, Q, "Forest", Zone::Battlefield);
        let card = put(&mut g, P, name, Zone::Hand);
        let target = match name {
            "Sulfurous Blast" => None,
            "Blur of Blades" | "First Volley" => Some(Target::Card(theirs)),
            _ => Some(Target::Card(land)),
        };
        cast(&mut g, card, target);
        settle(&mut g);
        let (own, opposing, damage, other) = match name {
            "Aftershock" => (3, 0, 0, 0),
            "Devastate" => (1, 1, 1, 1),
            "Sulfurous Blast" => (3, 3, 3, 3),
            "First Volley" => (0, 1, 0, 1),
            "Blur of Blades" => (0, 2, 0, 0),
            _ => (0, 0, 0, 0),
        };
        assert_eq!(g.state.players[0].life, 20 - own, "{name}");
        assert_eq!(g.state.players[1].life, 20 - opposing);
        assert_eq!(g.object_view(mine).damage, damage);
        assert_eq!(g.object_view(theirs).damage, other);
        if target == Some(Target::Card(land)) {
            assert_eq!(g.object_view(land).zone, Zone::Graveyard);
        }
        if name == "Blur of Blades" {
            assert_eq!(g.counter_count(theirs, CounterKind::MinusOne), 1);
        }
        if name == "Fire of Orthanc" {
            attack(&mut g, mine);
            advance(&mut g, |g| g.state.pending == Pending::Blockers);
            reject(
                &mut g,
                Action::Block {
                    blocker: theirs,
                    attacker: mine,
                },
            );
        }
    }
}

#[test]
fn counters_and_optional_targets_survive_the_untap() {
    for (name, take) in [
        ("The Art of Tea", false),
        ("The Art of Tea", true),
        ("Gift of the Viper", true),
    ] {
        let mut g = scenario(P);
        let bear = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        g.state.objects[bear as usize].tapped = true;
        let card = put(&mut g, P, name, Zone::Hand);
        act(&mut g, Action::AnnounceCast { card });
        if take {
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(bear),
                },
            );
        }
        if g.legal_actions().contains(&Action::FinishTargets) {
            act(&mut g, Action::FinishTargets);
        }
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.counter_count(bear, CounterKind::PlusOne), u64::from(take));
        if name == "Gift of the Viper" {
            assert!(!g.object_view(bear).tapped);
            for kind in [CounterKind::Reach, CounterKind::Deathtouch] {
                assert_eq!(g.counter_count(bear, kind), 1);
            }
        } else {
            assert_eq!(tokens(&g, P, Card::from_catalogue_id(5246)).len(), 1);
        }
    }
}

#[test]
fn team_bonuses_check_subtypes_after_creating_tokens() {
    for (name, kind, p, t, kw) in [
        ("Call to Glory", "Eiganjo Exemplar", 1, 1, Keywords::NONE),
        ("Rally at the Hornburg", "Hill Giant", 0, 0, Keywords::NONE),
        ("Rush of Battle", "Elvish Warrior", 2, 1, Keywords::LIFELINK),
        (
            "Surge of Thoughtweft",
            "Amrou Kithkin",
            1,
            1,
            Keywords::NONE,
        ),
        ("Break of Day", "Hill Giant", 1, 1, Keywords::INDESTRUCTIBLE),
    ] {
        let mut g = scenario(P);
        g.state.players[0].life = 5;
        let unit = put(&mut g, P, kind, Zone::Battlefield);
        let (a, b) = stats(&g, unit);
        let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let card = put(&mut g, P, name, Zone::Hand);
        g.state.objects[unit as usize].tapped = true;
        cast(&mut g, card, None);
        settle(&mut g);
        assert_eq!(stats(&g, unit), (a + p, b + t), "{name}");
        assert!(g.keywords(unit).contains(kw), "{name}");
        assert_eq!(stats(&g, enemy), (3, 3));
        assert_eq!(g.object_view(unit).tapped, name != "Call to Glory");
        if name == "Rally at the Hornburg" {
            let ids = tokens(&g, P, Card::from_catalogue_id(5241));
            assert_eq!(ids.len(), 2);
            for id in ids {
                assert!(g.keywords(id).contains(Keywords::HASTE));
            }
        }
        if name == "Surge of Thoughtweft" {
            assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
        }
    }
}

#[test]
fn both_borrowed_knowledge_modes_discard_in_a_private_order_but_count_different_hands() {
    for mode in [0, 1] {
        let mut g = scenario(P);
        let card = put(&mut g, P, "Borrowed Knowledge", Zone::Hand);
        put(&mut g, Q, "Forest", Zone::Hand);
        let first = put(&mut g, P, "Bear Cub", Zone::Hand);
        let second = put(&mut g, P, "Mountain", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card });
        act(&mut g, Action::ChooseMode { mode });
        if mode == 0 {
            choose_targets(&mut g, &[Target::Player(Q)]);
        }
        pay(&mut g);
        pass_pair(&mut g);
        assert_eq!(
            g.state.pending,
            Pending::EffectDiscard {
                player: P,
                remaining: 2
            }
        );
        apply_raw_and_index(&mut g, Action::Discard { card: second });
        assert_eq!(g.object_view(second).zone, Zone::Hand);
        assert!(
            g.observe(Q)
                .objects
                .iter()
                .all(|o| o.id != first && o.id != second)
        );
        apply_raw_and_index(&mut g, Action::Discard { card: first });
        settle(&mut g);
        assert_eq!(g.hand_count(P), if mode == 0 { 1 } else { 2 });
        assert_eq!(g.hand_count(Q), 1);
        assert_eq!(g.state.players[P.index()].cards_discarded_this_turn, 2);
    }
}

#[test]
fn winds_and_wager_allow_the_same_private_order_before_the_simultaneous_discard() {
    for (name, draws) in [("Dangerous Wager", 2), ("Tolarian Winds", 3)] {
        let mut g = scenario(P);
        let hand = ["Forest", "Island", "Mountain"].map(|s| put(&mut g, P, s, Zone::Hand));
        let spell = put(&mut g, P, name, Zone::Hand);
        cast(&mut g, spell, None);
        pass_pair(&mut g);
        for (i, &card) in hand.iter().rev().enumerate() {
            assert_eq!(
                g.state.pending,
                Pending::EffectDiscard {
                    player: P,
                    remaining: hand.len() - i
                }
            );
            assert_eq!(g.hand_count(P), 3);
            assert_eq!(g.state.players[0].cards_discarded_this_turn, 0);
            assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
            assert!(g.observe(Q).objects.iter().all(|o| !hand.contains(&o.id)));
            if i > 0 {
                reject(&mut g, Action::Discard { card: hand[2] });
            }
            apply_raw_and_index(&mut g, Action::Discard { card });
        }
        settle(&mut g);
        assert!(
            hand.iter()
                .all(|&id| g.object_view(id).zone == Zone::Graveyard)
        );
        assert_eq!(g.state.players[0].cards_discarded_this_turn, 3);
        assert_eq!(g.hand_count(P), draws);
    }
}

#[test]
fn hand_and_graveyard_counts_follow_zone_changes() {
    for name in [
        "Gnaw to the Bone",
        "Invigorating Falls",
        "Ghoul's Feast",
        "Inner Calm, Outer Strength",
        "Rush of Knowledge",
        "Wandering Stream",
        "Tolarian Winds",
        "Burning Inquiry",
    ] {
        let mut g = scenario(P);
        let body = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let one = put(&mut g, P, "Forest", Zone::Hand);
        let two = put(&mut g, P, "Swamp", Zone::Hand);
        for p in [P, P, Q] {
            put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
        }
        put(&mut g, P, "Swamp", Zone::Graveyard);
        for land in ["Island", "Island", "Plains"] {
            put(&mut g, P, land, Zone::Battlefield);
        }
        let card = put(&mut g, P, name, Zone::Hand);
        let aimed = matches!(name, "Inner Calm, Outer Strength" | "Ghoul's Feast");
        cast(&mut g, card, aimed.then_some(Target::Card(body)));
        if name == "Tolarian Winds" {
            pass_pair(&mut g);
            for card in [one, two] {
                apply_raw_and_index(&mut g, Action::Discard { card });
            }
        }
        settle(&mut g);
        match name {
            "Gnaw to the Bone" | "Wandering Stream" => {
                assert_eq!(g.state.players[0].life, 24, "{name}")
            }
            "Invigorating Falls" => assert_eq!(g.state.players[0].life, 23),
            "Ghoul's Feast" => assert_eq!(stats(&g, body), (5, 3)),
            "Inner Calm, Outer Strength" => assert_eq!(stats(&g, body), (5, 5)),
            "Rush of Knowledge" => assert_eq!(g.state.players[0].cards_drawn_this_turn, 4),
            "Tolarian Winds" => {
                for id in [one, two] {
                    assert_eq!(g.object_view(id).zone, Zone::Graveyard);
                }
                assert_eq!(g.state.players[0].cards_drawn_this_turn, 2);
            }
            _ => {
                for p in [P, Q] {
                    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 3);
                    assert_eq!(
                        g.state
                            .objects
                            .iter()
                            .filter(|o| o.owner == p && o.zone == Zone::Hand)
                            .count(),
                        if p == P { 2 } else { 0 }
                    );
                }
            }
        }
    }
}
