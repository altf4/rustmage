use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
use super::keywords::pass_pair;

use crate::flows::{advance, apply_raw_and_index, attack, choose_targets, spree};
const Q: Player = Player::P1;

#[test]
fn divided_damage_locks_shares_for_legal_and_departed_targets() {
    for (name, total) in [
        ("Arc Lightning", 3),
        ("Aerial Volley", 3),
        ("Fire at Will", 3),
        ("Pyrotechnics", 4),
        ("Boulderfall", 5),
        ("Rock Slide", 4),
        ("Meteor Shower", 4),
    ] {
        let mut g = scenario(P);
        let combat = matches!(name, "Fire at Will" | "Rock Slide");
        let body = if name == "Aerial Volley" {
            "Shivan Dragon"
        } else {
            "Colossal Dreadmaw"
        };
        let a = put(&mut g, P, body, Zone::Battlefield);
        let b = put(&mut g, P, body, Zone::Battlefield);
        let invalid = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let spell = put(&mut g, P, name, Zone::Hand);
        if combat {
            advance(&mut g, |g| g.state.pending == Pending::Attackers);
            for card in [a, b] {
                act(&mut g, Action::Attack { card });
            }
            act(&mut g, Action::FinishAttackers);
            g.state.players[0].mana = [8; 6];
        }
        act(&mut g, Action::AnnounceCast { card: spell });
        if name == "Fire at Will" {
            choose(&mut g, |a| matches!(a, Action::ChooseSpellCost { .. }));
        }
        if name == "Rock Slide" || name == "Meteor Shower" {
            act(
                &mut g,
                Action::ChooseX {
                    value: if combat { 4 } else { 3 },
                },
            );
        }
        if combat || name == "Aerial Volley" {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(invalid),
                },
            );
        }
        choose_targets(&mut g, &[Target::Card(a), Target::Card(b)]);
        reject(&mut g, Action::AllocateTargetAmount { amount: 0 });
        act(&mut g, Action::AllocateTargetAmount { amount: total - 1 });
        act(&mut g, Action::AllocateTargetAmount { amount: 1 });
        pay(&mut g);
        let mut stale = g.clone();
        stale.move_object(b, Zone::Graveyard);
        settle(&mut stale);
        settle(&mut g);
        assert_eq!(g.object_view(a).damage, i128::from(total - 1), "{name}");
        assert_eq!(g.object_view(b).damage, 1);
        assert_eq!(stale.object_view(a).damage, i128::from(total - 1));
    }
}

#[test]
fn named_cards_count_both_graveyards_and_exclude_the_spell_on_the_stack() {
    for name in [
        "Accumulated Knowledge",
        "Life Burst",
        "Feast of Flesh",
        "Kjeldoran War Cry",
    ] {
        let mut g = scenario(P);
        for p in [P, Q] {
            put(&mut g, p, name, Zone::Graveyard);
            put(&mut g, p, "Shock", Zone::Graveyard);
        }
        let a = put(&mut g, P, "Shivan Dragon", Zone::Battlefield);
        let b = put(&mut g, Q, "Shivan Dragon", Zone::Battlefield);
        let spell = put(&mut g, P, name, Zone::Hand);
        let target = match name {
            "Life Burst" => Some(Target::Player(Q)),
            "Feast of Flesh" => Some(Target::Card(b)),
            _ => None,
        };
        cast(&mut g, spell, target);
        settle(&mut g);
        match name {
            "Accumulated Knowledge" => assert_eq!(g.state.players[0].cards_drawn_this_turn, 3),
            "Life Burst" => assert_eq!(g.state.players[1].life, 32),
            "Feast of Flesh" => {
                assert_eq!(g.state.players[0].life, 23);
                assert_eq!(g.object_view(b).damage, 3);
            }
            _ => {
                assert_eq!(stats(&g, a), (8, 8));
                assert_eq!(stats(&g, b), (5, 5));
            }
        }
    }
}

#[test]
fn damage_and_life_sample_the_printed_permanents_and_graveyards() {
    for (name, own, other) in [
        ("Essence Harvest", 23, 17),
        ("Blood Tithe", 23, 17),
        ("Profane Prayers", 22, 18),
        ("Scrapyard Salvo", 20, 18),
        ("Hobbit's Sting", 20, 20),
        ("Giant's Ire", 20, 16),
        ("Accelerated Mutation", 20, 20),
        ("Chandra's Fury", 20, 16),
        ("Dryad's Caress", 24, 20),
    ] {
        let mut g = scenario(P);
        let a = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let b = put(&mut g, Q, "Shivan Dragon", Zone::Battlefield);
        for p in [P, Q] {
            put(&mut g, p, "Soul Warden", Zone::Battlefield);
            put(&mut g, p, "Bone Saw", Zone::Graveyard);
        }
        put(&mut g, P, "Bone Saw", Zone::Graveyard);
        let spell = put(&mut g, P, name, Zone::Hand);
        if name == "Dryad's Caress" {
            g.state.players[0].mana = [1, 0, 0, 0, 5, 0];
            g.state.objects[a as usize].tapped = true;
        }
        let target = match name {
            "Blood Tithe" | "Dryad's Caress" => None,
            "Hobbit's Sting" | "Accelerated Mutation" => Some(Target::Card(b)),
            _ => Some(Target::Player(Q)),
        };
        cast(&mut g, spell, target);
        settle(&mut g);
        assert_eq!(
            (g.state.players[0].life, g.state.players[1].life),
            (own, other),
            "{name}"
        );
        match name {
            "Giant's Ire" => assert_eq!(g.state.players[0].cards_drawn_this_turn, 1),
            "Chandra's Fury" => {
                assert_eq!(g.object_view(b).damage, 1);
                assert_eq!(g.object_view(a).damage, 0);
            }
            "Hobbit's Sting" => assert_eq!(g.object_view(b).damage, 2),
            "Accelerated Mutation" => assert_eq!(stats(&g, b), (9, 9)),
            "Dryad's Caress" => assert!(!g.object_view(a).tapped),
            _ => {}
        }
    }
}

#[test]
fn delirium_raid_and_main_phase_timing_change_the_outcome() {
    for name in [
        "Might Beyond Reason",
        "Unholy Heat",
        "Might of Old Krosa",
        "Firecannon Blast",
        "Arrow Storm",
        "Pinpoint Avalanche",
    ] {
        for bonus in [false, true] {
            let mut g = scenario(P);
            let b = put(&mut g, Q, "Colossal Dreadmaw", Zone::Battlefield);
            let s = put(&mut g, P, name, Zone::Hand);
            let delirium = matches!(name, "Might Beyond Reason" | "Unholy Heat");
            if delirium {
                for card in ["Forest", "Grizzly Bears", "Shock"] {
                    put(&mut g, P, card, Zone::Graveyard);
                }
                // A fourth type belonging to the target's controller never qualifies.
                put(&mut g, Q, "Bone Saw", Zone::Graveyard);
            } else if bonus {
                for card in ["Forest", "Grizzly Bears", "Shock", "Bone Saw"] {
                    put(&mut g, P, card, Zone::Graveyard);
                }
                g.state.players[0].attacked_this_turn = true;
            } else if name == "Might of Old Krosa" {
                advance(&mut g, |g| g.state.pending == Pending::Attackers);
                act(&mut g, Action::FinishAttackers);
                g.state.players[0].mana = [8; 6];
            }
            if matches!(name, "Arrow Storm" | "Pinpoint Avalanche") {
                let shield = put(&mut g, P, "Hold at Bay", Zone::Hand);
                cast(&mut g, shield, Some(Target::Card(b)));
                settle(&mut g);
            }
            cast(&mut g, s, Some(Target::Card(b)));
            if delirium && bonus {
                // Both instants check the caster's graveyard on resolution.
                put(&mut g, P, "Bone Saw", Zone::Graveyard);
            }
            settle(&mut g);
            match name {
                "Might Beyond Reason" => assert_eq!(
                    g.counter_count(b, CounterKind::PlusOne),
                    if bonus { 3 } else { 2 }
                ),
                "Might of Old Krosa" => {
                    assert_eq!(stats(&g, b), if bonus { (10, 10) } else { (8, 8) })
                }
                "Arrow Storm" => assert_eq!(g.object_view(b).damage, if bonus { 5 } else { 0 }),
                "Pinpoint Avalanche" => assert_eq!(g.object_view(b).damage, 4),
                _ if bonus => assert_eq!(g.object_view(b).zone, Zone::Graveyard, "{name}"),
                _ => assert_eq!(
                    g.object_view(b).damage,
                    if name == "Unholy Heat" { 2 } else { 3 }
                ),
            }
        }
    }
}

#[test]
fn graveyard_type_union_shares_one_tally_and_tracks_both_owners() {
    for (sources, repeats) in [(8, 8), (24, 8), (8, 32), (24, 32)] {
        let mut g = scenario(Q);
        for _ in 0..repeats {
            for owner in [P, Q] {
                put(&mut g, owner, "Island", Zone::Graveyard);
            }
        }
        put(&mut g, P, "Grizzly Bears", Zone::Graveyard);
        let artifact = put(&mut g, Q, "Bone Saw", Zone::Graveyard);
        let goyfs: Vec<_> = (0..sources)
            .map(|_| put(&mut g, P, "Tarmogoyf", Zone::Battlefield))
            .collect();
        Game::take_graveyard_card_type_rows();
        {
            let query = g.characteristic_query().with_stat_provider_index();
            for &card in &goyfs {
                let body = query.stats(card);
                assert_eq!((body.power, body.toughness), (3, 4));
            }
        }
        assert_eq!(Game::take_graveyard_card_type_rows(), g.state.objects.len());
        g.move_object(artifact, Zone::Exile);
        assert_eq!(stats(&g, goyfs[0]), (2, 3));
    }
}

#[test]
fn exile_replacements_distinguish_damage_death_and_prevention() {
    for name in [
        "Pillar of Flame",
        "Yamabushi's Flame",
        "Annihilating Fire",
        "Yamabushi's Storm",
        "Smite the Deathless",
    ] {
        for protected in [false, true] {
            let mut g = scenario(P);
            let b = put(&mut g, Q, "Llanowar Elves", Zone::Battlefield);
            let spell = put(&mut g, P, name, Zone::Hand);
            if protected {
                let shield = put(&mut g, P, "Hold at Bay", Zone::Hand);
                cast(&mut g, shield, Some(Target::Card(b)));
                settle(&mut g);
            }
            cast(
                &mut g,
                spell,
                (name != "Yamabushi's Storm").then_some(Target::Card(b)),
            );
            settle(&mut g);
            if protected {
                assert_eq!(g.object_view(b).zone, Zone::Battlefield);
                let kill = put(&mut g, P, "Murder", Zone::Hand);
                cast(&mut g, kill, Some(Target::Card(b)));
                settle(&mut g);
            }
            assert_eq!(
                g.object_view(b).zone,
                if protected && name != "Smite the Deathless" {
                    Zone::Graveyard
                } else {
                    Zone::Exile
                },
                "{name}"
            );
        }
    }
    for name in ["Pillar of Flame", "Yamabushi's Flame", "Annihilating Fire"] {
        let mut g = scenario(P);
        let walker = put(&mut g, Q, "Liliana of the Veil", Zone::Battlefield);
        let spell = put(&mut g, P, name, Zone::Hand);
        cast(&mut g, spell, Some(Target::Card(walker)));
        settle(&mut g);
        if g.object_view(walker).zone == Zone::Battlefield {
            let extra = put(&mut g, P, "Shock", Zone::Hand);
            cast(&mut g, extra, Some(Target::Card(walker)));
            settle(&mut g);
        }
        assert_eq!(g.object_view(walker).zone, Zone::Graveyard);
    }
}

#[test]
fn token_spells_assign_the_correct_controller_and_characteristics() {
    for (name, token, count, owner) in [
        ("Spawning Breath", 13274, 1, P),
        ("Essence Feed", 13274, 3, P),
        ("Make Mischief", 7236, 1, P),
        ("Renegade's Getaway", 5487, 1, P),
        ("Beckon Apparition", 5477, 1, P),
        ("Generous Gift", 5301, 1, Q),
    ] {
        let mut g = scenario(P);
        let a = put(
            &mut g,
            Q,
            "Hill Giant",
            if name == "Beckon Apparition" {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            },
        );
        let spell = put(&mut g, P, name, Zone::Hand);
        let target = if name == "Essence Feed" {
            Target::Player(Q)
        } else {
            Target::Card(a)
        };
        cast(&mut g, spell, Some(target));
        settle(&mut g);
        let tokens = g.controlled_token_ids(owner).collect::<Vec<_>>();
        assert_eq!(tokens.len(), count, "{name}");
        for id in tokens {
            assert_eq!(g.object_view(id).card, Card::from_catalogue_id(token));
        }
        match name {
            "Essence Feed" => {
                assert_eq!((g.state.players[0].life, g.state.players[1].life), (23, 17))
            }
            "Generous Gift" => assert_eq!(g.object_view(a).zone, Zone::Graveyard),
            "Beckon Apparition" => assert_eq!(g.object_view(a).zone, Zone::Exile),
            "Renegade's Getaway" => assert!(g.keywords(a).contains(Keywords::INDESTRUCTIBLE)),
            _ => assert_eq!(g.object_view(a).damage, 1),
        }
    }
}

#[test]
fn temporary_changes_leave_only_permanent_counters() {
    for name in [
        "Mark of Mutiny",
        "Eyeblight Massacre",
        "Provoke",
        "Harmless Assault",
    ] {
        let mut g = scenario(P);
        let a = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let elf = put(&mut g, P, "Llanowar Elves", Zone::Battlefield);
        let b = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let spell = put(&mut g, P, name, Zone::Hand);
        let target = matches!(name, "Provoke" | "Mark of Mutiny");
        g.state.objects[b as usize].tapped = target;
        cast(&mut g, spell, target.then_some(Target::Card(b)));
        settle(&mut g);
        assert!(!g.object_view(b).tapped);
        match name {
            "Mark of Mutiny" => {
                assert!(g.keywords(b).contains(Keywords::HASTE));
                assert_eq!(g.object_view(b).controller, P);
                advance(&mut g, |g| g.state.pending == Pending::Attackers);
                act(&mut g, Action::FinishAttackers);
                advance(&mut g, |g| g.state.active == Q);
                assert_eq!(g.object_view(b).controller, Q);
                assert_eq!(stats(&g, b), (4, 4));
                assert!(!g.keywords(b).contains(Keywords::HASTE));
            }
            "Eyeblight Massacre" => {
                assert_eq!(stats(&g, a), (1, 1));
                assert_eq!(stats(&g, b), (1, 1));
                assert_eq!(stats(&g, elf), (1, 1));
            }
            _ => {
                attack(&mut g, a);
                advance(&mut g, |g| g.state.pending == Pending::Blockers);
                if name == "Provoke" {
                    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
                    reject(&mut g, Action::FinishBlockers);
                    act(
                        &mut g,
                        Action::Block {
                            blocker: b,
                            attacker: a,
                        },
                    );
                    act(&mut g, Action::FinishBlockers);
                } else {
                    act(
                        &mut g,
                        Action::Block {
                            blocker: b,
                            attacker: a,
                        },
                    );
                    act(&mut g, Action::FinishBlockers);
                    advance(&mut g, |g| g.state.step == Step::CombatDamage);
                    assert_eq!(g.object_view(a).zone, Zone::Graveyard);
                    assert_eq!(g.object_view(b).damage, 0);
                }
            }
        }
    }
}

#[test]
fn variable_player_sets_include_both_graveyards() {
    for mode in 0..4 {
        let mut g = scenario(P);
        let a = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let e = put(&mut g, Q, "Glorious Anthem", Zone::Battlefield);
        let graves = [P, Q].map(|p| put(&mut g, p, "Forest", Zone::Graveyard));
        let both = [Target::Player(P), Target::Player(Q)];
        let spell = put(
            &mut g,
            P,
            if mode == 3 {
                "Hunters' Feast"
            } else {
                "Thraben Charm"
            },
            Zone::Hand,
        );
        match mode {
            0 => spree(&mut g, spell, mode, &[Target::Card(a)]),
            1 => spree(&mut g, spell, mode, &[Target::Card(e)]),
            2 => spree(&mut g, spell, mode, &both),
            _ => announce(&mut g, spell, &both),
        }
        settle(&mut g);
        match mode {
            0 => assert_eq!(g.object_view(a).damage, 2),
            1 => assert_eq!(g.object_view(e).zone, Zone::Graveyard),
            2 => {
                for id in graves {
                    assert_eq!(g.object_view(id).zone, Zone::Exile);
                }
            }
            _ => {
                for p in &g.state.players {
                    assert_eq!(p.life, 26);
                }
            }
        }
    }
}

#[test]
fn spending_different_colors_affects_the_draw_or_shrink() {
    for name in ["Brilliant Spectrum", "Roilmage's Trick"] {
        for n in [2, 4] {
            let mut g = scenario(P);
            let b = put(&mut g, Q, "Shivan Dragon", Zone::Battlefield);
            let a = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
            let spell = put(&mut g, P, name, Zone::Hand);
            g.state.players[0].mana = if n == 2 {
                [3, 1, 0, 0, 0, 0]
            } else {
                [1, 1, 1, 1, 0, 0]
            };
            cast(&mut g, spell, None);
            pass_pair(&mut g);
            if name == "Brilliant Spectrum" {
                assert_eq!(g.state.players[0].cards_drawn_this_turn, n);
                for _ in 0..2 {
                    if g.state.pending == Pending::Priority {
                        break;
                    }
                    choose(&mut g, |act| matches!(act, Action::Discard { .. }));
                }
                settle(&mut g);
                assert_eq!(g.hand_count(P) as u64, n - 2);
            } else {
                settle(&mut g);
                assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
                assert_eq!(stats(&g, b), (5 - i128::from(n), 5));
                assert_eq!(stats(&g, a), (2, 2));
            }
        }
    }
}

#[test]
fn mass_block_restrictions_apply_only_above_the_threshold() {
    for name in ["Demoralize", "Barrage of Boulders"] {
        for active in [true, false] {
            let mut g = scenario(P);
            let a = put(
                &mut g,
                P,
                if active {
                    "Colossal Dreadmaw"
                } else {
                    "Hill Giant"
                },
                Zone::Battlefield,
            );
            let b = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
            let c = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
            for _ in 0..if active { 7 } else { 6 } {
                put(&mut g, P, "Forest", Zone::Graveyard);
            }
            let spell = put(&mut g, P, name, Zone::Hand);
            cast(&mut g, spell, None);
            settle(&mut g);
            if name == "Barrage of Boulders" {
                assert_eq!(g.object_view(b).damage, 1);
                assert_eq!(g.object_view(a).damage, 0);
            } else {
                assert!(g.keywords(b).contains(Keywords::MENACE));
            }
            attack(&mut g, a);
            advance(&mut g, |g| g.state.pending == Pending::Blockers);
            for blocker in [b, c] {
                let action = Action::Block {
                    blocker,
                    attacker: a,
                };
                if active {
                    reject(&mut g, action);
                } else {
                    apply_raw_and_index(&mut g, action);
                }
            }
        }
    }
}
