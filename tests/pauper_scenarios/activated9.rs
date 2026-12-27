//! Multi-card costs, search, prevention, and temporary changes to combat.
use crate::flows::{advance, apply_raw_and_index, attack, choose_targets};

use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn exact_cost(g: &mut Game, payment: Mana, start: Action) {
    if let Some(i) = payment.iter().position(|x| *x > 0) {
        let mut short = payment;
        short[i] -= 1;
        g.state.players[0].mana = short;
        reject(g, start.clone());
    }
    g.state.players[0].mana = payment;
    apply_raw_and_index(g, start);
}

const Q: Player = Player::P1;
const W: Mana = [1, 0, 0, 0, 0, 0];
const U: Mana = [0, 1, 0, 0, 0, 0];
const R: Mana = [0, 0, 0, 1, 0, 0];
const G: Mana = [0, 0, 0, 0, 1, 0];
fn choose_material(g: &mut Game, id: CardId) {
    let object = g.object_ref(id);
    apply_raw_and_index(g, Action::ChooseAdditionalCost { object });
}
fn committed(g: &mut Game) {
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
    assert_eq!(g.state.stack.len(), 1);
}
fn invalid(g: &mut Game, id: CardId) {
    reject(
        g,
        Action::ChooseTarget {
            target: Target::Card(id),
        },
    );
}
fn aim(g: &mut Game, id: CardId) {
    choose_targets(g, &[Target::Card(id)]);
}
fn ally(g: &mut Game, name: &str) -> CardId {
    put(g, P, name, Zone::Battlefield)
}
fn enemy(g: &mut Game, name: &str) -> CardId {
    put(g, Q, name, Zone::Battlefield)
}
fn generic(n: u32) -> Mana {
    [0, 0, 0, 0, 0, n]
}
fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn cleanup(g: &mut Game) {
    g.begin_step(Step::Cleanup);
    g.finish_cleanup();
}
fn grave(g: &mut Game, n: &str) -> CardId {
    put(g, P, n, Zone::Graveyard)
}
fn reject_material(g: &mut Game, id: CardId) {
    let object = g.object_ref(id);
    reject(g, Action::ChooseAdditionalCost { object });
}
fn untap(g: &mut Game, player: Player, id: CardId, locked: bool) {
    g.state.active = player;
    g.begin_step(Step::Untap);
    assert!(!g.untap_active_player());
    assert_eq!(g.object_view(id).tapped, locked);
}
#[test]
fn multiple_card_costs_check_ownership_and_finish_atomically() {
    let mut g = scenario(P);
    let source = grave(&mut g, "Advanced Stitchwing");
    let first = put(&mut g, P, "Forest", Zone::Hand);
    let wrong = put(&mut g, Q, "Shock", Zone::Hand);
    reject(&mut g, activate(source, 0));
    let second = put(&mut g, P, "Bear Cub", Zone::Hand);
    exact_cost(&mut g, [0, 1, 0, 0, 0, 2], activate(source, 0));
    reject_material(&mut g, wrong);
    choose_material(&mut g, first);
    reject_material(&mut g, first);
    choose_material(&mut g, second);
    committed(&mut g);
    settle(&mut g);
    for card in [first, second] {
        assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    }
    assert!(g.on_battlefield(source) && g.object_view(source).tapped);
    assert_eq!(g.keywords(source), Keywords::FLYING);
    for (name, n, payment) in [
        ("Cabal Inquisitor", 2, [0, 0, 1, 0, 0, 1]),
        ("Organ Grinder", 3, [0; 6]),
    ] {
        let mut g = scenario(P);
        let id = ally(&mut g, name);
        let hand = put(&mut g, Q, "Opt", Zone::Hand);
        put(&mut g, Q, "Forest", Zone::Hand);
        let foreign = put(&mut g, Q, "Shock", Zone::Graveyard);
        let limit = if n == 2 { 7 } else { 3 };
        let mut cards = vec![];
        for _ in 0..limit - 1 {
            cards.push(grave(&mut g, "Forest"));
        }
        reject(&mut g, activate(id, 0));
        cards.push(grave(&mut g, "Shock"));
        if n == 2 {
            g.state.step = Step::End;
            reject(&mut g, activate(id, 0));
            g.state.step = Step::Main1;
        }
        exact_cost(&mut g, payment, activate(id, 0));
        choose_targets(&mut g, &[Target::Player(Q)]);
        reject_material(&mut g, foreign);
        for card in cards.iter().take(n) {
            choose_material(&mut g, *card);
        }
        committed(&mut g);
        for (i, card) in cards.iter().enumerate() {
            assert_eq!(
                g.object_view(*card).zone,
                if i < n { Zone::Exile } else { Zone::Graveyard }
            );
        }
        assert!(g.object_view(id).tapped);
        if n == 2 {
            passes(&mut g);
            assert_eq!(g.actor(), Some(Q));
            act(&mut g, Action::Discard { card: hand });
        }
        settle(&mut g);
        if n == 2 {
            assert_eq!(g.object_view(hand).zone, Zone::Graveyard);
        } else {
            assert_eq!(g.state.players[1].life, 17);
        }
    }
}
#[test]
fn graveyard_recursion_and_separate_targets() {
    let mut g = scenario(P);
    let id = ally(&mut g, "Cabal Surgeon");
    let creature = grave(&mut g, "Bear Cub");
    let land = grave(&mut g, "Mountain");
    let other = grave(&mut g, "Shock");
    let foe = put(&mut g, Q, "Bear Cub", Zone::Graveyard);
    exact_cost(&mut g, [0, 0, 2, 0, 0, 2], activate(id, 0));
    invalid(&mut g, foe);
    invalid(&mut g, land);
    aim(&mut g, creature);
    choose_material(&mut g, land);
    choose_material(&mut g, other);
    committed(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(creature).zone, Zone::Hand);
    for card in [land, other] {
        assert_eq!(g.object_view(card).zone, Zone::Exile);
    }
    for name in ["Glorious Anthem", "Short Bow"] {
        let mut g = scenario(P);
        let id = ally(&mut g, "Nullmage Advocate");
        let target = enemy(&mut g, name);
        let wrong = grave(&mut g, "Bear Cub");
        let first = put(&mut g, Q, "Opt", Zone::Graveyard);
        let second = put(&mut g, Q, "Island", Zone::Graveyard);
        act(&mut g, activate(id, 0));
        invalid(&mut g, wrong);
        choose_targets(&mut g, &[Target::Card(first), Target::Card(second)]);
        invalid(&mut g, id);
        aim(&mut g, target);
        pay(&mut g);
        settle(&mut g);
        assert!(g.object_view(id).tapped);
        assert_eq!(g.object_view(target).zone, Zone::Graveyard);
        for card in [first, second] {
            assert_eq!(g.object_view(card).zone, Zone::Hand);
        }
    }
}
fn search(g: &mut Game, good: &[CardId], wrong: CardId) {
    assert!(g.observe(Q).search_choice.is_none());
    reject(g, Action::ChooseSearch { card: wrong });
    for &card in good {
        apply_raw_and_index(g, Action::ChooseSearch { card });
    }
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(g, Action::FinishSearch);
    }
}
#[test]
fn private_searches_follow_their_entry_or_death_event() {
    for (name, find) in [
        ("Avarax", "Avarax"),
        ("Liliana's Shade", "Swamp"),
        ("Yavimaya Elder", "Forest"),
    ] {
        let mut g = scenario(P);
        let first = put(&mut g, P, find, Zone::Library);
        let second = put(&mut g, P, "Island", Zone::Library);
        let other = put(&mut g, P, "Hill Giant", Zone::Library);
        let dies = name == "Yavimaya Elder";
        let id = if dies {
            let card = ally(&mut g, name);
            exact_cost(&mut g, generic(2), activate(card, 0));
            pay(&mut g);
            card
        } else {
            let card = put(&mut g, P, name, Zone::Hand);
            cast(&mut g, card, None);
            passes(&mut g);
            card
        };
        passes(&mut g);
        let mut declined = g.clone();
        act(&mut declined, Action::ChooseOptional { accept: false });
        settle(&mut declined);
        assert_eq!(declined.object_view(first).zone, Zone::Library);
        act(&mut g, Action::ChooseOptional { accept: true });
        search(&mut g, &[first, second][..if dies { 2 } else { 1 }], other);
        assert_eq!(g.object_view(first).zone, Zone::Hand);
        settle(&mut g);
        if dies {
            assert_eq!(g.object_view(second).zone, Zone::Hand);
            assert_eq!(g.object_view(other).zone, Zone::Hand);
            assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
        } else {
            let avarax = name == "Avarax";
            exact_cost(
                &mut g,
                if avarax {
                    [0, 0, 0, 1, 0, 1]
                } else {
                    [0, 0, 1, 0, 0, 0]
                },
                activate(id, 0),
            );
            pay(&mut g);
            settle(&mut g);
            assert_eq!(stats(&g, id), if avarax { (4, 3) } else { (2, 2) });
        }
    }
}
#[test]
fn artist_pays_both_costs_before_the_untapped_search() {
    let mut g = scenario(P);
    let id = ally(&mut g, "Dreamscape Artist");
    let old = ally(&mut g, "Forest");
    g.state.objects[old as usize].tapped = true;
    let discard = put(&mut g, P, "Opt", Zone::Hand);
    let lands = ["Island", "Mountain"].map(|n| put(&mut g, P, n, Zone::Library));
    let wrong = put(&mut g, P, "Evolving Wilds", Zone::Library);
    exact_cost(&mut g, [0, 1, 0, 0, 0, 2], activate(id, 0));
    for (clause, material) in [
        (CastCostClause::OriginDiscard(None), Some(discard)),
        (CastCostClause::Additional, Some(old)),
        (CastCostClause::Mana, None),
    ] {
        if g.legal_actions().contains(&Action::BeginOrderedCosts) {
            act(&mut g, Action::BeginOrderedCosts);
        }
        let position = g
            .state
            .announcing
            .as_ref()
            .unwrap()
            .cast_costs
            .as_ref()
            .unwrap()
            .clauses
            .iter()
            .position(|row| !row.paid && row.clause == clause)
            .unwrap();
        act(
            &mut g,
            Action::ChooseCastCost {
                clause: position as u16,
            },
        );
        if let Some(card) = material {
            choose_material(&mut g, card);
        } else {
            pay(&mut g);
        }
    }
    assert_eq!(g.object_view(discard).zone, Zone::Graveyard);
    assert_eq!(g.object_view(old).zone, Zone::Graveyard);
    assert!(g.object_view(id).tapped);
    passes(&mut g);
    search(&mut g, &lands, wrong);
    settle(&mut g);
    for card in lands {
        assert!(g.on_battlefield(card) && !g.object_view(card).tapped);
    }
}
#[test]
fn a_mystic_learns_only_the_top_card() {
    let mut g = scenario(P);
    let id = ally(&mut g, "Rootwater Mystic");
    let top = put(&mut g, Q, "Shock", Zone::Library);
    exact_cost(&mut g, [0, 1, 0, 0, 0, 1], activate(id, 0));
    choose_targets(&mut g, &[Target::Player(Q)]);
    pay(&mut g);
    settle(&mut g);
    let seen = g.observe(P).known_library_top[1].unwrap();
    assert_eq!(seen.card, g.object_view(top).card);
    assert_eq!(seen.object, RevealedLibraryCard::FACE_ONLY);
    assert!(g.observe(Q).known_library_top[1].is_none());
    assert_eq!(g.top_library_card(Q), Some(top));
}
#[test]
fn protection_prevention_and_blink_answer_a_spell() {
    for name in [
        "Benevolent Bodyguard",
        "Flickering Spirit",
        "Trained Pronghorn",
    ] {
        let mut g = scenario(Q);
        let id = ally(&mut g, name);
        let target = if name == "Benevolent Bodyguard" {
            ally(&mut g, "Bear Cub")
        } else {
            id
        };
        let foe = enemy(&mut g, "Bear Cub");
        let discard = put(&mut g, P, "Forest", Zone::Hand);
        let spell = put(&mut g, Q, "Shock", Zone::Hand);
        let original = g.object_ref(target);
        cast(&mut g, spell, Some(Target::Card(target)));
        act(&mut g, Action::Pass);
        exact_cost(
            &mut g,
            if name == "Flickering Spirit" {
                [1, 0, 0, 0, 0, 3]
            } else {
                [0; 6]
            },
            activate(id, 0),
        );
        if name == "Benevolent Bodyguard" {
            invalid(&mut g, foe);
            aim(&mut g, target);
        }
        if name == "Trained Pronghorn" {
            choose_material(&mut g, discard);
        }
        if matches!(g.state.pending, Pending::PayCosts { .. }) {
            pay(&mut g);
        }
        if name == "Benevolent Bodyguard" {
            passes(&mut g);
            apply_raw_and_index(&mut g, Action::ChooseKeyword { index: 3 });
            assert_eq!(g.object_view(id).zone, Zone::Graveyard);
        }
        settle(&mut g);
        assert!(g.on_battlefield(target));
        assert_eq!(g.object_view(target).damage, 0);
        if name == "Flickering Spirit" {
            assert_ne!(g.object_ref(target), original);
        }
        if name == "Trained Pronghorn" {
            assert_eq!(g.object_view(discard).zone, Zone::Graveyard);
        }
    }
}
#[test]
fn exert_makes_two_of_one_color_and_skips_the_next_untap() {
    for ability in [0, 1] {
        for color in 0..5 {
            let mut g = scenario(P);
            let card = ally(&mut g, "Oasis Ritualist");
            g.state.players[0].mana = [0; 6];
            let mut production = [0; 6];
            production[color] = 1 + u32::from(ability);
            apply_raw_and_index(
                &mut g,
                Action::ActivateMana {
                    card,
                    ability,
                    production,
                    payment: [0; 6],
                    counter_payment: Counters::default(),
                },
            );
            assert_eq!(g.state.players[0].mana, production);
            assert_eq!(g.observe(P).exertions.is_some(), ability == 1);
            untap(&mut g, P, card, ability == 1);
            untap(&mut g, P, card, false);
        }
    }
}

#[test]
fn land_changes_and_animation_leave_the_original_types_at_cleanup() {
    for name in [
        "Balduvian Conjurer",
        "Silvanus's Invoker",
        "Myr Landshaper",
        "Tideshaper Mystic",
    ] {
        let mut g = scenario(P);
        let id = ally(&mut g, name);
        let ours = name == "Silvanus's Invoker";
        let land = put(
            &mut g,
            if ours { P } else { Q },
            "Snow-Covered Forest",
            Zone::Battlefield,
        );
        let plain = enemy(&mut g, "Plains");
        g.state.objects[land as usize].tapped = true;
        if name == "Tideshaper Mystic" {
            g.state.active = Q;
            reject(&mut g, activate(id, 0));
            g.state.active = P;
        }
        exact_cost(&mut g, generic(if ours { 8 } else { 0 }), activate(id, 0));
        if ours || name == "Balduvian Conjurer" {
            invalid(&mut g, plain);
        }
        aim(&mut g, land);
        pay(&mut g);
        passes(&mut g);
        if name == "Tideshaper Mystic" {
            apply_raw_and_index(
                &mut g,
                Action::ChooseBasicLandType {
                    land_type: BasicLandType::Island,
                },
            );
        }
        settle(&mut g);
        match name {
            "Myr Landshaper" => assert_eq!(g.object_view(land).kinds, 18),
            "Tideshaper Mystic" => {
                assert!(g.has_subtype(land, "Island") && !g.has_subtype(land, "Forest"))
            }
            _ => {
                assert_eq!(g.object_view(land).kinds, 3);
                assert_eq!(g.object_view(land).tapped, !ours);
                assert_eq!(stats(&g, land), if ours { (8, 8) } else { (2, 2) });
                if ours {
                    assert!(g.has_subtype(land, "Elemental"));
                    assert_eq!(g.keywords(land), Keywords::HASTE.union(Keywords::TRAMPLE));
                }
            }
        }
        cleanup(&mut g);
        assert!(g.has_subtype(land, "Forest"));
        assert!(!g.has_subtype(land, "Island"));
        assert_eq!(g.object_view(land).kinds, 2);
    }
}
#[test]
fn temporary_forms_change_characteristics_and_types() {
    let mut g = scenario(P);
    let id = ally(&mut g, "Bogardan Dragonheart");
    let ally = ally(&mut g, "Bear Cub");
    act(&mut g, activate(id, 0));
    reject_material(&mut g, id);
    choose_material(&mut g, ally);
    committed(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, id), (4, 4));
    assert!(g.has_subtype(id, "Dragon") && !g.has_subtype(id, "Human"));
    assert_eq!(g.keywords(id), Keywords::FLYING.union(Keywords::HASTE));
    cleanup(&mut g);
    assert_eq!(stats(&g, id), (2, 2));
    assert!(g.has_subtype(id, "Human") && !g.has_subtype(id, "Dragon"));
    let mut g = scenario(P);
    let id = put(&mut g, P, "Cloudchaser Kestrel", Zone::Hand);
    let goal = enemy(&mut g, "Glorious Anthem");
    let other = enemy(&mut g, "Forest");
    cast(&mut g, id, None);
    passes(&mut g);
    invalid(&mut g, other);
    aim(&mut g, goal);
    settle(&mut g);
    assert_eq!(g.object_view(goal).zone, Zone::Graveyard);
    exact_cost(&mut g, W, activate(id, 0));
    aim(&mut g, other);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(other).colors, 1);
    cleanup(&mut g);
    assert_eq!(g.object_view(other).colors, 0);
}
fn blocks(g: &mut Game, attacker: CardId, blocker: CardId) {
    act(g, Action::Block { attacker, blocker });
    act(g, Action::FinishBlockers);
}
fn through_damage(g: &mut Game) {
    advance(g, |g| {
        g.state.step == Step::EndCombat && g.state.pending == Pending::Priority
    });
}
#[test]
fn combat_prevention_covers_both_players() {
    for name in ["Spore Frog", "Kami of False Hope"] {
        for blocked in [false, true] {
            let mut g = scenario(P);
            let id = ally(&mut g, name);
            let attacker = ally(&mut g, "Bear Cub");
            let blocker = enemy(&mut g, "Bear Cub");
            attack(&mut g, attacker);
            act(&mut g, activate(id, 0));
            pay(&mut g);
            settle(&mut g);
            assert_eq!(g.object_view(id).zone, Zone::Graveyard);
            advance(&mut g, |g| g.state.pending == Pending::Blockers);
            if blocked {
                blocks(&mut g, attacker, blocker);
            } else {
                act(&mut g, Action::FinishBlockers);
            }
            through_damage(&mut g);
            assert_eq!(g.state.players[1].life, 20);
            for card in [attacker, blocker] {
                assert!(g.on_battlefield(card));
                assert_eq!(g.object_view(card).damage, 0);
            }
        }
    }
}
#[test]
fn required_blocks_and_freezing_trigger_during_combat() {
    for (name, price) in [
        ("Goblin Fire Fiend", R),
        ("Loathsome Catoblepas", [0, 0, 0, 0, 1, 2]),
        ("Rampant Elephant", G),
        ("Matsu-Tribe Birdstalker", G),
        ("Matsu-Tribe Decoy", [0, 0, 0, 0, 1, 2]),
    ] {
        let mut g = scenario(P);
        let id = ally(&mut g, name);
        let blocker = enemy(&mut g, "Ancient Brontodon");
        exact_cost(&mut g, price, activate(id, 0));
        if matches!(name, "Rampant Elephant" | "Matsu-Tribe Decoy") {
            aim(&mut g, blocker);
        }
        pay(&mut g);
        settle(&mut g);
        if name == "Goblin Fire Fiend" {
            assert_eq!(stats(&g, id), (2, 1));
        }
        if name == "Matsu-Tribe Birdstalker" {
            assert_eq!(g.keywords(id), Keywords::REACH);
        }
        attack(&mut g, id);
        advance(&mut g, |g| g.state.pending == Pending::Blockers);
        if name != "Matsu-Tribe Birdstalker" {
            reject(&mut g, Action::FinishBlockers);
        }
        blocks(&mut g, id, blocker);
        if name == "Loathsome Catoblepas" {
            advance(&mut g, |g| {
                matches!(g.state.pending, Pending::Targets { .. })
            });
            aim(&mut g, blocker);
            settle(&mut g);
            assert_eq!(stats(&g, blocker), (6, 6));
        }
        through_damage(&mut g);
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
        if name.starts_with("Matsu-Tribe") {
            assert!(g.object_view(blocker).tapped);
            untap(&mut g, Q, blocker, true);
            untap(&mut g, Q, blocker, false);
        }
    }
}
#[test]
fn wither_marks_damage_as_counters_and_beacon_untaps_after_damage() {
    let mut g = scenario(P);
    let id = ally(&mut g, "Fang Skulkin");
    let attacker = ally(&mut g, "Walking Corpse");
    let blocker = enemy(&mut g, "Ancient Brontodon");
    exact_cost(&mut g, generic(2), activate(id, 0));
    invalid(&mut g, blocker);
    aim(&mut g, attacker);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.keywords(attacker), Keywords::WITHER);
    attack(&mut g, attacker);
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    blocks(&mut g, attacker, blocker);
    through_damage(&mut g);
    assert_eq!(g.counter_count(blocker, CounterKind::MinusOne), 2);
    assert_eq!(g.object_view(blocker).damage, 0);
    let mut g = scenario(P);
    let hawk = ally(&mut g, "Beacon Hawk");
    exact_cost(&mut g, W, activate(hawk, 0));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, hawk), (1, 2));
    attack(&mut g, hawk);
    advance(&mut g, |g| {
        matches!(g.state.pending, Pending::Targets { .. })
    });
    aim(&mut g, hawk);
    passes(&mut g);
    for accept in [true, false] {
        let mut branch = g.clone();
        apply_raw_and_index(&mut branch, Action::ChooseOptional { accept });
        settle(&mut branch);
        assert_eq!(branch.object_view(hawk).tapped, !accept);
        assert_eq!(branch.state.players[1].life, 19);
    }
}
#[test]
fn removing_and_paying_material_changes_a_creature() {
    let mut g = scenario(P);
    let id = put(&mut g, P, "Chainbreaker", Zone::Hand);
    cast(&mut g, id, None);
    settle(&mut g);
    assert_eq!(stats(&g, id), (1, 1));
    assert_eq!(g.counter_count(id, CounterKind::MinusOne), 2);
    g.state.objects[id as usize].summoning_sick = false;
    exact_cost(&mut g, generic(3), activate(id, 0));
    aim(&mut g, id);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, id), (2, 2));
    assert_eq!(g.counter_count(id, CounterKind::MinusOne), 1);
    let id = ally(&mut g, "Torpid Moloch");
    let lands = ["Forest", "Island"].map(|n| ally(&mut g, n));
    reject(&mut g, activate(id, 0));
    let third = ally(&mut g, "Plains");
    act(&mut g, activate(id, 0));
    reject_material(&mut g, id);
    for land in [lands[0], lands[1], third] {
        choose_material(&mut g, land);
    }
    committed(&mut g);
    settle(&mut g);
    assert_eq!(g.keywords(id), Keywords::NONE);
    for land in [lands[0], lands[1], third] {
        assert_eq!(g.object_view(land).zone, Zone::Graveyard);
    }
    cleanup(&mut g);
    assert_eq!(g.keywords(id), Keywords::DEFENDER);
}
