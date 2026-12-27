//! Search, reveal, and private library manipulations for Pauper spells.
use super::combat_spells::resolve_scry;
use crate::flows::{announce_activation, apply_raw_and_index, choose_targets, tokens};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;
fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn hand(g: &mut Game, name: &str) -> CardId {
    put(g, P, name, Zone::Hand)
}
fn library(g: &mut Game, name: &str) -> CardId {
    put(g, P, name, Zone::Library)
}
fn ally(g: &mut Game, name: &str) -> CardId {
    put(g, P, name, Zone::Battlefield)
}
fn play(g: &mut Game, name: &str) {
    let card = hand(g, name);
    cast(g, card, None);
    passes(g);
}
fn finish_search(g: &mut Game, ids: &[CardId]) {
    for &card in ids {
        apply_raw_and_index(g, Action::ChooseSearch { card });
    }
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(g, Action::FinishSearch);
    }
    settle(g);
}
fn choose_material(g: &mut Game, id: CardId) {
    let object = g.object_ref(id);
    apply_raw_and_index(g, Action::ChooseAdditionalCost { object });
}
fn finish_payment(g: &mut Game) {
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
}
fn wait_for_draw(g: &mut Game) {
    let before = g.state.players[0].cards_drawn_this_turn;
    let top = *g.state.players[0].library.last().unwrap();
    g.state.active = Q;
    g.begin_step(Step::Upkeep);
    g.prepare_triggers();
    assert_eq!(g.state.stack.len(), 1);
    settle(g);
    assert_eq!(g.object_view(top).zone, Zone::Hand);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, before + 1);
}
#[test]
fn searches_check_type_intersections_destination_and_limits() {
    for (name, good, bad, count, zone, tapped) in [
        (
            "Beneath the Sands",
            "Island",
            "Jetmir's Garden",
            1,
            Zone::Battlefield,
            true,
        ),
        ("Farseek", "Plains", "Forest", 1, Zone::Battlefield, true),
        (
            "Gaea's Bounty",
            "Jetmir's Garden",
            "Island",
            2,
            Zone::Hand,
            false,
        ),
        (
            "Into the North",
            "Snow-Covered Island",
            "Island",
            1,
            Zone::Battlefield,
            true,
        ),
        (
            "Lay of the Land",
            "Wastes",
            "Jetmir's Garden",
            1,
            Zone::Hand,
            false,
        ),
        ("Merchant Scroll", "Opt", "Divination", 1, Zone::Hand, false),
        (
            "Nature's Lore",
            "Forest",
            "Island",
            1,
            Zone::Battlefield,
            false,
        ),
        (
            "Ranger's Path",
            "Forest",
            "Plains",
            2,
            Zone::Battlefield,
            true,
        ),
        ("Safewright Quest", "Plains", "Island", 1, Zone::Hand, false),
        (
            "Skyshroud Claim",
            "Forest",
            "Plains",
            2,
            Zone::Battlefield,
            false,
        ),
        (
            "Spoils of Victory",
            "Mountain",
            "Wastes",
            1,
            Zone::Battlefield,
            false,
        ),
        (
            "Three Visits",
            "Forest",
            "Mountain",
            1,
            Zone::Battlefield,
            false,
        ),
    ] {
        let mut g = scenario(P);
        let hits = [0; 2].map(|_| library(&mut g, good));
        let miss = library(&mut g, bad);
        let enemy = put(&mut g, Q, good, Zone::Library);
        let card = hand(&mut g, name);
        if name == "Safewright Quest" {
            act(&mut g, Action::AnnounceCast { card });
            let options = g.observe(P).cost_choices;
            assert_eq!(options.len(), 2);
            for option in options {
                let mut branch = g.clone();
                act(&mut branch, Action::ChooseSpellCost { cost: option.index });
                pay(&mut branch);
                passes(&mut branch);
                finish_search(&mut branch, &hits[..1]);
                assert_eq!(branch.object_view(hits[0]).zone, Zone::Hand);
            }
            choose(&mut g, |a| matches!(a, Action::ChooseSpellCost { .. }));
            pay(&mut g);
        } else {
            cast(&mut g, card, None);
        }
        passes(&mut g);
        assert!(g.observe(P).search_choice.is_some(), "{name}");
        assert!(g.observe(Q).search_choice.is_none());
        reject(&mut g, Action::ChooseSearch { card: miss });
        reject(&mut g, Action::ChooseSearch { card: enemy });
        if name == "Merchant Scroll" {
            let red = library(&mut g, "Shock");
            reject(&mut g, Action::ChooseSearch { card: red });
        }
        let mut declined = g.clone();
        finish_search(&mut declined, &[]);
        assert_eq!(declined.object_view(hits[0]).zone, Zone::Library);
        finish_search(&mut g, &hits[..count]);
        for id in &hits[..count] {
            assert_eq!(g.object_view(*id).zone, zone, "{name}");
            assert_eq!(g.object_view(*id).tapped, tapped, "{name}");
        }
        if count == 1 {
            assert_eq!(g.object_view(hits[1]).zone, Zone::Library);
        }
    }
}

#[test]
fn land_searches_collect_their_cost_and_resolve_secondary_effects() {
    for (name, sacrifice, count, token) in [
        ("Crop Rotation", true, 1, None),
        ("Growth Spasm", false, 1, Some(13274)),
        ("Harrow", true, 2, None),
        ("Many Partings", false, 1, Some(5246)),
        ("Renewal", true, 1, None),
    ] {
        let mut g = scenario(P);
        let hits = [0; 2].map(|_| library(&mut g, "Island"));
        let nonbasic = library(&mut g, "Command Tower");
        let card = hand(&mut g, name);
        let cub = ally(&mut g, "Bear Cub");
        if sacrifice {
            reject(&mut g, Action::AnnounceCast { card });
            let cost = ally(&mut g, "Forest");
            act(&mut g, Action::AnnounceCast { card });
            let object = g.object_ref(cub);
            reject(&mut g, Action::ChooseAdditionalCost { object });
            choose_material(&mut g, cost);
            finish_payment(&mut g);
            assert_eq!(g.object_view(cost).zone, Zone::Graveyard);
        } else {
            cast(&mut g, card, None);
        }
        passes(&mut g);
        if name == "Crop Rotation" {
            finish_search(&mut g, &[nonbasic]);
            assert!(g.on_battlefield(nonbasic) && !g.object_view(nonbasic).tapped);
        } else {
            reject(&mut g, Action::ChooseSearch { card: nonbasic });
            finish_search(&mut g, &hits[..count]);
            for &id in &hits[..count] {
                assert_eq!(
                    g.object_view(id).zone,
                    if name == "Many Partings" {
                        Zone::Hand
                    } else {
                        Zone::Battlefield
                    }
                );
                assert_eq!(g.object_view(id).tapped, name == "Growth Spasm");
            }
        }
        if let Some(index) = token {
            assert_eq!(tokens(&g, P, Card::from_catalogue_id(index)).len(), 1);
        }
        if name == "Renewal" {
            wait_for_draw(&mut g);
        }
    }
}

#[test]
fn cycling_and_four_land_condition_use_distinct_actions() {
    for n in [4, 5] {
        let mut g = scenario(P);
        for _ in 0..n {
            ally(&mut g, "Forest");
        }
        let found = library(&mut g, "Mountain");
        play(&mut g, "Edge of Autumn");
        if n == 4 {
            finish_search(&mut g, &[found]);
            assert!(g.on_battlefield(found) && g.object_view(found).tapped);
        } else {
            settle(&mut g);
            assert_eq!(g.object_view(found).zone, Zone::Library);
        }
    }
    for name in ["Edge of Autumn", "Beneath the Sands"] {
        let mut g = scenario(P);
        let card = hand(&mut g, name);
        let top = library(&mut g, "Mountain");
        let land = ally(&mut g, "Forest");
        if name == "Edge of Autumn" {
            g.state.players[0].mana = [0; 6];
            announce_activation(&mut g, card, 0);
            choose_material(&mut g, land);
            finish_payment(&mut g);
            assert_eq!(g.object_view(land).zone, Zone::Graveyard);
        } else {
            super::keywords::pay_activation(&mut g, card, 0, [0, 0, 0, 0, 0, 2], None);
        }
        assert_eq!(g.object_view(card).zone, Zone::Graveyard);
        settle(&mut g);
        assert_eq!(g.object_view(top).zone, Zone::Hand);
    }
}

#[test]
fn destroyed_lands_leave_the_right_player_searching() {
    for name in [
        "Frenzied Tilling",
        "Mwonvuli Acid-Moss",
        "Geomancer's Gambit",
    ] {
        let mut g = scenario(P);
        let land = put(&mut g, Q, "Island", Zone::Battlefield);
        let theirs = name == "Geomancer's Gambit";
        let player = if theirs { Q } else { P };
        let hit = put(&mut g, player, "Forest", Zone::Library);
        let miss = put(
            &mut g,
            player,
            if name == "Mwonvuli Acid-Moss" {
                "Island"
            } else {
                "Jetmir's Garden"
            },
            Zone::Library,
        );
        let card = hand(&mut g, name);
        cast(&mut g, card, Some(Target::Card(land)));
        passes(&mut g);
        assert_eq!(g.object_view(land).zone, Zone::Graveyard);
        if theirs {
            let mut decline = g.clone();
            act(&mut decline, Action::ChooseOptional { accept: false });
            settle(&mut decline);
            assert_eq!(decline.object_view(hit).zone, Zone::Library);
            assert_eq!(decline.state.players[0].cards_drawn_this_turn, 1);
            act(&mut g, Action::ChooseOptional { accept: true });
        }
        assert_eq!(g.actor(), Some(player));
        reject(&mut g, Action::ChooseSearch { card: miss });
        finish_search(&mut g, &[hit]);
        assert!(g.on_battlefield(hit));
        assert_eq!(g.object_view(hit).tapped, !theirs);
        assert_eq!(
            g.state.players[0].cards_drawn_this_turn,
            if theirs { 1 } else { 0 }
        );
    }
}

#[test]
fn kicker_changes_the_land_count() {
    for kicked in [false, true] {
        let mut g = scenario(P);
        let card = hand(&mut g, "Primal Growth");
        let cub = ally(&mut g, "Bear Cub");
        let plains = [0; 2].map(|_| library(&mut g, "Plains"));
        act(&mut g, Action::AnnounceCast { card });
        act(&mut g, Action::ChooseKicker { pay: kicked });
        if kicked {
            choose_material(&mut g, cub);
        }
        finish_payment(&mut g);
        assert_eq!(g.on_battlefield(cub), !kicked);
        passes(&mut g);
        finish_search(&mut g, &plains[..1 + usize::from(kicked)]);
        assert!(g.on_battlefield(plains[0]) && !g.object_view(plains[0]).tapped);
        assert_eq!(g.on_battlefield(plains[1]), kicked);
    }
}

#[test]
fn charm_modes_select_search_return_or_flight() {
    for mode in 0..3 {
        let mut g = scenario(P);
        let card = hand(&mut g, "Evolution Charm");
        let land = library(&mut g, "Plains");
        let dead = put(&mut g, P, "Bear Cub", Zone::Graveyard);
        let live = ally(&mut g, "Hill Giant");
        act(&mut g, Action::AnnounceCast { card });
        act(&mut g, Action::ChooseMode { mode });
        if mode != 0 {
            choose_targets(&mut g, &[Target::Card(if mode == 1 { dead } else { live })]);
        }
        pay(&mut g);
        if mode == 0 {
            passes(&mut g);
            finish_search(&mut g, &[land]);
        } else {
            settle(&mut g);
        }
        assert_eq!(g.object_view(land).zone == Zone::Hand, mode == 0);
        assert_eq!(g.object_view(dead).zone == Zone::Hand, mode == 1);
        assert_eq!(g.keywords(live) == Keywords::FLYING, mode == 2);
    }
}

#[test]
fn searches_scale_domain_after_entry() {
    let mut g = scenario(P);
    let land = library(&mut g, "Plains");
    ally(&mut g, "Forest");
    ally(&mut g, "Forest");
    ally(&mut g, "Island");
    let card = hand(&mut g, "Exploding Borders");
    cast(&mut g, card, Some(Target::Player(Q)));
    passes(&mut g);
    finish_search(&mut g, &[land]);
    assert!(g.on_battlefield(land) && g.object_view(land).tapped);
    assert_eq!(g.state.players[1].life, 17);
}
fn finish_selection(g: &mut Game) {
    for _ in 0..9 {
        let Some(action) = g.legal_actions().into_iter().find(|a| {
            matches!(
                a,
                Action::FinishLibrarySelection | Action::OrderLibraryBottom { .. }
            )
        }) else {
            break;
        };
        act(g, action);
    }
}
fn select(g: &mut Game, card: CardId) {
    apply_raw_and_index(g, Action::SelectLibrary { card });
}
#[test]
fn public_selections_reveal_the_pool_and_move_the_remainder() {
    for (name, look, hit, miss, n) in [
        ("Malevolent Rumble", 4, "Short Bow", "Shock", 1),
        ("Kruphix's Insight", 6, "Holy Strength", "Bear Cub", 3),
        ("Beast Hunt", 3, "Bear Cub", "Forest", 2),
        ("Commune with the Gods", 5, "Holy Strength", "Forest", 1),
        ("Grisly Salvage", 5, "Forest", "Shock", 1),
        ("Scout the Borders", 5, "Bear Cub", "Shock", 1),
        ("Lair Delve", 2, "Forest", "Shock", 1),
        ("Pieces of the Puzzle", 5, "Divination", "Bear Cub", 2),
    ] {
        let mut g = scenario(P);
        let wrong: Vec<_> = (0..look - n).map(|_| library(&mut g, miss)).collect();
        let chosen: Vec<_> = (0..n).map(|_| library(&mut g, hit)).collect();
        play(&mut g, name);
        for p in [P, Q] {
            let view = g.observe(p).library_selection.unwrap();
            assert!(view.public);
            assert_eq!(view.remaining.len(), look, "{name}");
        }
        reject(&mut g, Action::SelectLibrary { card: wrong[0] });
        if matches!(name, "Beast Hunt" | "Lair Delve") {
            reject(&mut g, Action::FinishLibrarySelection);
        } else {
            let mut decline = g.clone();
            finish_selection(&mut decline);
            settle(&mut decline);
            assert_eq!(decline.object_view(chosen[0]).zone, Zone::Graveyard);
        }
        for id in &chosen {
            select(&mut g, *id);
        }
        finish_selection(&mut g);
        settle(&mut g);
        for id in chosen {
            assert_eq!(g.object_view(id).zone, Zone::Hand, "{name}");
        }
        for id in wrong {
            if name == "Lair Delve" {
                assert_eq!(g.state.players[0].library.first(), Some(&id));
            } else {
                assert_eq!(g.object_view(id).zone, Zone::Graveyard, "{name}");
            }
        }
        if name == "Malevolent Rumble" {
            assert_eq!(tokens(&g, P, Card::from_catalogue_id(13274)).len(), 1);
        }
    }
}
#[test]
fn private_selections_choose_cards_and_order_the_unseen_remainder() {
    for (name, look, hit, miss, n, grave) in [
        ("Ancient Stirrings", 5, "Short Bow", "Bear Cub", 1, false),
        ("Bitter Revelation", 4, "Island", "Mountain", 2, true),
        (
            "Commune with Dinosaurs",
            5,
            "Ancient Brontodon",
            "Bear Cub",
            1,
            false,
        ),
        ("Forbidden Alchemy", 4, "Island", "Mountain", 1, true),
        ("Machinate", 3, "Island", "Mountain", 1, false),
        ("Nagging Thoughts", 2, "Island", "Mountain", 1, true),
        ("Peer Through Depths", 5, "Opt", "Bear Cub", 1, false),
        ("Seek the Wilds", 4, "Bear Cub", "Shock", 1, false),
        ("Uncovered Clues", 4, "Divination", "Bear Cub", 2, false),
    ] {
        let mut g = scenario(P);
        if name == "Machinate" {
            for _ in 0..3 {
                ally(&mut g, "Short Bow");
            }
            put(&mut g, Q, "Short Bow", Zone::Battlefield);
        }
        let below = library(&mut g, hit);
        let others: Vec<_> = (0..look - n).map(|_| library(&mut g, miss)).collect();
        let chosen: Vec<_> = (0..n).map(|_| library(&mut g, hit)).collect();
        play(&mut g, name);
        let view = g.observe(P).library_selection.unwrap();
        assert_eq!(view.remaining.len(), look, "{name}");
        assert!(g.observe(Q).library_selection.is_none(), "{name}");
        reject(&mut g, Action::SelectLibrary { card: below });
        if !grave && name != "Machinate" {
            reject(&mut g, Action::SelectLibrary { card: others[0] });
        } else {
            reject(&mut g, Action::FinishLibrarySelection);
        }
        for id in chosen.iter().copied() {
            select(&mut g, id);
        }
        finish_selection(&mut g);
        settle(&mut g);
        for id in chosen {
            assert_eq!(g.object_view(id).zone, Zone::Hand);
            if !grave && name != "Machinate" {
                assert!(g.observe(Q).known_hand.contains(&g.object_ref(id)));
            }
        }
        assert_eq!(g.state.players[0].library.last(), Some(&below));
        for id in others {
            if grave {
                assert_eq!(g.object_view(id).zone, Zone::Graveyard);
            } else {
                assert!(
                    g.state.players[0]
                        .library
                        .iter()
                        .take(look - n)
                        .any(|&card| card == id)
                );
            }
        }
        assert_eq!(
            g.state.players[0].life,
            if name == "Bitter Revelation" { 18 } else { 20 }
        );
    }
}
#[test]
fn flashback_and_madness_repeat_the_private_selection_under_their_own_cost() {
    for madness in [false, true] {
        let mut g = scenario(P);
        let selected = library(&mut g, "Island");
        let card = if madness {
            let outlet = ally(&mut g, "Putrid Imp");
            let card = hand(&mut g, "Nagging Thoughts");
            announce_activation(&mut g, outlet, 0);
            choose_material(&mut g, card);
            finish_payment(&mut g);
            assert_eq!(g.object_view(card).zone, Zone::Exile);
            passes(&mut g);
            let object = g.object_ref(card);
            apply_raw_and_index(
                &mut g,
                Action::CastExiledDuringResolution {
                    object,
                    face: CastFace::Normal,
                },
            );
            act(
                &mut g,
                Action::PayCosts {
                    payment: [0, 1, 0, 0, 0, 1],
                },
            );
            if g.legal_actions().contains(&Action::FinishResolutionCasts) {
                act(&mut g, Action::FinishResolutionCasts);
            }
            card
        } else {
            let card = put(&mut g, P, "Forbidden Alchemy", Zone::Graveyard);
            act(&mut g, Action::AnnounceFlashback { card });
            act(
                &mut g,
                Action::PayCosts {
                    payment: [0, 0, 1, 0, 0, 6],
                },
            );
            card
        };
        passes(&mut g);
        assert_eq!(
            g.observe(P).library_selection.unwrap().remaining.len(),
            if madness { 2 } else { 4 }
        );
        select(&mut g, selected);
        finish_selection(&mut g);
        settle(&mut g);
        assert_eq!(g.object_view(selected).zone, Zone::Hand);
        assert_eq!(
            g.object_view(card).zone,
            if madness {
                Zone::Graveyard
            } else {
                Zone::Exile
            }
        );
    }
}
#[test]
fn reordering_before_a_draw_keeps_contents_private() {
    for name in ["Ponder", "Omen", "Index"] {
        let mut g = scenario(P);
        let count = if name == "Index" { 5 } else { 3 };
        let cards: Vec<_> = (0..count).map(|_| library(&mut g, "Island")).collect();
        play(&mut g, name);
        assert_eq!(
            g.observe(P).library_selection.unwrap().remaining.len(),
            count
        );
        assert!(g.observe(Q).library_selection.is_none());
        for &id in &cards {
            select(&mut g, id);
        }
        act(&mut g, Action::FinishLibrarySelection);
        let offset = if name == "Index" {
            0
        } else {
            let mut shuffle = g.clone();
            apply_raw_and_index(&mut shuffle, Action::ChooseOptional { accept: true });
            settle(&mut shuffle);
            assert_eq!(shuffle.state.players[0].cards_drawn_this_turn, 1);
            apply_raw_and_index(&mut g, Action::ChooseOptional { accept: false });
            assert_eq!(g.object_view(cards[0]).zone, Zone::Hand);
            1
        };
        settle(&mut g);
        assert!(
            g.state.players[0]
                .library
                .iter()
                .rev()
                .take(count - offset)
                .eq(&cards[offset..])
        );
    }
}
#[test]
fn the_owner_or_the_spell_determines_library_destination() {
    let mut g = scenario(P);
    let target = put(&mut g, Q, "Short Bow", Zone::Battlefield);
    let deglamer = hand(&mut g, "Deglamer");
    cast(&mut g, deglamer, Some(Target::Card(target)));
    settle(&mut g);
    assert!(g.state.players[1].library.contains(&target));
    for n in [0, 2, 4] {
        let mut g = scenario(P);
        let card = hand(&mut g, "Deem Inferior");
        let creature = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let land = put(&mut g, Q, "Forest", Zone::Battlefield);
        g.state.players[0].cards_drawn_this_turn = n;
        g.state.players[0].mana = [0, 1, 0, 0, 0, 3u32.saturating_sub(n as u32)];
        act(&mut g, Action::AnnounceCast { card });
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(land),
            },
        );
        choose_targets(&mut g, &[Target::Card(creature)]);
        pay(&mut g);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        passes(&mut g);
        assert_eq!(g.actor(), Some(Q));
        for destination in [
            LibraryDestination::SecondFromTop,
            LibraryDestination::Bottom,
        ] {
            let mut child = g.clone();
            let object = child.object_ref(creature);
            apply_raw_and_index(
                &mut child,
                Action::ChooseLibraryDestination {
                    object,
                    destination,
                },
            );
            settle(&mut child);
            let library = &child.state.players[1].library;
            let index = if destination == LibraryDestination::Bottom {
                0
            } else {
                library.len() - 2
            };
            assert_eq!(library[index], creature);
        }
    }
}
#[test]
fn discounts_count_the_right_characteristics() {
    for has_pair in [false, true] {
        let mut g = scenario(P);
        ally(&mut g, "Yargle, Glutton of Urborg");
        put(
            &mut g,
            if has_pair { P } else { Q },
            "Ghalta, Primal Hunger",
            Zone::Battlefield,
        );
        let card = hand(&mut g, "Arwen's Gift");
        g.state.players[0].mana = [0, 1, 0, 0, 0, 2];
        if !has_pair {
            reject(&mut g, Action::AnnounceCast { card });
            g.state.players[0].mana[5] += 1;
        }
        cast(&mut g, card, None);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        resolve_scry(&mut g, 2);
        assert_eq!(g.state.players[0].cards_drawn_this_turn, 2);
    }
}
#[test]
fn graveyard_order_is_private_and_draw_timing_is_explicit() {
    for name in ["Bone Harvest", "Frantic Salvage", "Reinforcements"] {
        let mut g = scenario(P);
        let kind = if name == "Frantic Salvage" {
            "Short Bow"
        } else {
            "Bear Cub"
        };
        let chosen = [0; 2].map(|_| put(&mut g, P, kind, Zone::Graveyard));
        let other = put(&mut g, Q, kind, Zone::Graveyard);
        let card = hand(&mut g, name);
        act(&mut g, Action::AnnounceCast { card });
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(other),
            },
        );
        choose_targets(&mut g, &chosen.map(Target::Card));
        pay(&mut g);
        passes(&mut g);
        assert!(g.observe(Q).effect_choice.is_none());
        for id in chosen.into_iter().rev() {
            let object = g.object_ref(id);
            apply_raw_and_index(&mut g, Action::ChooseEffectObject { object });
        }
        settle(&mut g);
        if name != "Frantic Salvage" {
            assert_eq!(g.state.players[0].library.last(), Some(&chosen[1]));
        }
        if name == "Bone Harvest" {
            wait_for_draw(&mut g);
        }
        if name != "Reinforcements" {
            assert_eq!(g.object_view(chosen[1]).zone, Zone::Hand);
            assert_eq!(g.state.players[0].library.last(), Some(&chosen[0]));
        } else {
            let pile = &g.state.players[0].library;
            assert_eq!(pile[pile.len() - 2], chosen[0]);
        }
    }
}
#[test]
fn upkeep_draws_wait_for_the_next_turn() {
    for name in ["Clairvoyance", "Ray of Erasure"] {
        let mut g = scenario(P);
        let secret = put(&mut g, Q, "Island", Zone::Hand);
        let milled = put(&mut g, Q, "Hill Giant", Zone::Library);
        let card = hand(&mut g, name);
        cast(&mut g, card, Some(Target::Player(Q)));
        passes(&mut g);
        if name == "Clairvoyance" {
            let view = g.observe(P).hand_choice.unwrap();
            assert_eq!(view.kind, HandChoiceKind::LookOnly);
            assert!(view.inspected_cards.unwrap().iter().any(|o| o.id == secret));
            assert!(g.observe(Q).hand_choice.is_none());
            apply_raw_and_index(&mut g, Action::ChooseHandCard { object: None });
        } else {
            assert_eq!(g.object_view(milled).zone, Zone::Graveyard);
        }
        settle(&mut g);
        assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
        wait_for_draw(&mut g);
    }
}
#[test]
fn grapple_can_return_a_card_it_just_milled() {
    let mut g = scenario(P);
    let prior = put(&mut g, P, "Bear Cub", Zone::Graveyard);
    let spell = library(&mut g, "Shock");
    let land = library(&mut g, "Island");
    let creature = library(&mut g, "Hill Giant");
    play(&mut g, "Grapple with the Past");
    let object = g.object_ref(spell);
    reject(&mut g, Action::SelectGraveyardReturn { object });
    for id in [prior, land, creature] {
        let mut child = g.clone();
        let object = child.object_ref(id);
        apply_raw_and_index(&mut child, Action::SelectGraveyardReturn { object });
        settle(&mut child);
        assert_eq!(child.object_view(id).zone, Zone::Hand);
        assert_eq!(child.object_view(spell).zone, Zone::Graveyard);
    }
}
#[test]
fn impulse_permissions_and_teamwork_cover_both_payment_branches() {
    for (name, teamwork) in [
        ("Mjölnir's Might", false),
        ("Crossover Collaboration", false),
        ("Crossover Collaboration", true),
    ] {
        let mut g = scenario(P);
        let helper = ally(&mut g, "Bear Cub");
        let next = library(&mut g, "Hill Giant");
        let top = library(&mut g, "Bear Cub");
        let card = hand(&mut g, name);
        let single = name == "Mjölnir's Might";
        if single {
            cast(&mut g, card, Some(Target::Player(Q)));
        } else {
            act(&mut g, Action::AnnounceCast { card });
            apply_raw_and_index(&mut g, Action::ChooseTeamwork { pay: teamwork });
            for _ in 0..8 {
                match g.state.pending {
                    Pending::CastCosts { .. } => {
                        choose(&mut g, |a| matches!(a, Action::ChooseCastCost { .. }))
                    }
                    Pending::TeamworkPayment { .. } => {
                        let object = g.object_ref(helper);
                        apply_raw_and_index(&mut g, Action::ChooseTeammate { object });
                        act(&mut g, Action::FinishTeamwork);
                    }
                    Pending::PayCosts { .. } => pay(&mut g),
                    Pending::Priority => break,
                    ref other => panic!("unexpected teamwork choice {other:?}"),
                }
            }
        }
        settle(&mut g);
        assert_eq!(g.state.players[1].life, if single { 16 } else { 20 });
        assert_eq!(g.object_view(helper).tapped, teamwork);
        assert_eq!(
            tokens(&g, P, crate::flows::TREASURE).len(),
            usize::from(teamwork)
        );
        assert_eq!(g.object_view(top).zone, Zone::Exile);
        assert_eq!(
            g.object_view(next).zone,
            if single { Zone::Library } else { Zone::Exile }
        );
        apply_raw_and_index(&mut g, Action::AnnounceExile { card: top });
        pay(&mut g);
        settle(&mut g);
        assert!(g.on_battlefield(top));
    }
}
#[test]
fn sudden_storm_freezes_the_exact_targets_before_scrying() {
    for n in 0..=2 {
        let mut g = scenario(P);
        let pair = [0; 2].map(|_| put(&mut g, Q, "Bear Cub", Zone::Battlefield));
        let card = hand(&mut g, "Sudden Storm");
        act(&mut g, Action::AnnounceCast { card });
        choose_targets(&mut g, &pair.map(Target::Card)[..n]);
        pay(&mut g);
        resolve_scry(&mut g, 1);
        g.state.active = Q;
        assert!(!g.untap_active_player());
        for (i, id) in pair.iter().enumerate() {
            assert_eq!(g.object_view(*id).tapped, i < n);
        }
        assert!(!g.untap_active_player());
        assert!(pair.iter().all(|id| !g.object_view(*id).tapped));
    }
}
#[test]
fn amass_follows_the_optional_recovery() {
    for recover in [false, true] {
        let mut g = scenario(P);
        let hit = put(&mut g, P, "Opt", Zone::Graveyard);
        let miss = put(&mut g, P, "Bear Cub", Zone::Graveyard);
        let card = hand(&mut g, "Treason of Isengard");
        act(&mut g, Action::AnnounceCast { card });
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(miss),
            },
        );
        choose_targets(&mut g, &[Target::Card(hit)][..usize::from(recover)]);
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.state.players[0].library.last() == Some(&hit), recover);
        let army = tokens(&g, P, Card::from_catalogue_id(15270));
        assert_eq!(army.len(), 1);
        assert!(g.has_subtype(army[0], "Orc"));
        assert_eq!(stats(&g, army[0]), (2, 2));
    }
}
#[test]
fn put_away_counters_even_when_the_shuffle_is_declined() {
    let mut g = scenario(P);
    let dead = put(&mut g, P, "Forest", Zone::Graveyard);
    let spell = hand(&mut g, "Bear Cub");
    let card = hand(&mut g, "Put Away");
    cast(&mut g, spell, None);
    act(&mut g, Action::AnnounceCast { card });
    choose_targets(&mut g, &[Target::Spell(spell), Target::Card(dead)]);
    pay(&mut g);
    passes(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
    for accept in [false, true] {
        let mut child = g.clone();
        apply_raw_and_index(&mut child, Action::ChooseOptional { accept });
        settle(&mut child);
        assert_eq!(
            child.object_view(dead).zone,
            if accept {
                Zone::Library
            } else {
                Zone::Graveyard
            }
        );
    }
}
