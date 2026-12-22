//! Existence of a payment is independent of automatic payment policy.
use crate::auto_tap_control::rhythm_funding;
use crate::support::*;
use rustmage_core::engine::funding::{
    FundingGoal, FundingState, planner::TEST_PAYMENT_PROJECTIONS,
};
use rustmage_core::engine::*;
use std::collections::BTreeSet;

const P: Player = Player::P0;

fn rhythm() -> (Game, CardId) {
    let mut g = scenario(P);
    g.state.players[P.index()].mana = [0; 6];
    g.state.players[P.index()].life = 8;
    g.state.turn = 15;
    let card = put(&mut g, P, "Nature's Rhythm", Zone::Hand);
    (g, card)
}

fn menu(g: &Game, label: &str) -> (Vec<Action>, usize) {
    let before = g.snapshot();
    TEST_PAYMENT_PROJECTIONS.set(0);
    let start = std::time::Instant::now();
    let view = g.observe(P);
    let elapsed = start.elapsed();
    let count = TEST_PAYMENT_PROJECTIONS.get();
    eprintln!(
        "{label} {elapsed:?} states={count} actions={}",
        view.actions.len()
    );
    assert_eq!(before, g.snapshot());
    (view.actions, count)
}

fn check_range(g: &Game, card: CardId, maximum: u32) {
    let domain = g.scalar_x_intervals(P, card);
    assert_eq!(
        domain.intervals,
        [XInterval {
            minimum: 0,
            maximum
        }]
    );
    assert!(domain.alternating.is_empty());
}

fn mixed(lands: usize) -> (Game, CardId) {
    let (mut g, card) = rhythm();
    for i in 0..lands {
        if i == 2 {
            put(&mut g, P, "Gene Pollinator", Zone::Battlefield);
        }
        let name = [
            "Blooming Marsh",
            "Forest",
            "Overgrown Tomb",
            "Starting Town",
            "Starting Town",
            "Stomping Ground",
            "Swamp",
            "Wastewood Verge",
        ][i % 8];
        put(&mut g, P, name, Zone::Battlefield);
    }
    for _ in 0..2 {
        spawn(&mut g, P, crate::treasure(), Zone::Battlefield);
    }
    (g, card)
}

fn with_dormant_tender((mut game, card): (Game, CardId)) -> (Game, CardId) {
    let id = put(&mut game, P, "Molt Tender", Zone::Battlefield);
    game.state.objects[id as usize].tapped = true;
    (game, card)
}

#[test]
fn dormant_exile_tap_preserves_order_and_cost() {
    let board = mixed(8);
    let (actions, _) = menu(&board.0, "mixed control");
    let (mut g, card) = with_dormant_tender(board);
    let (extra, states) = menu(&g, "dormant tap");
    assert_eq!(actions, extra);
    assert_eq!(actions.len(), 75);
    assert!(states <= 32, "expanded {states} states");
    check_range(&g, card, 8);

    for (seat, name) in [
        (P.other(), "Ashiok, Wicked Manipulator"),
        (P, "Mirran Safehouse"),
    ] {
        let top = g.top_library_card(seat).unwrap();
        g.state.objects[top as usize].card = rustmage::Card::from_name(name).unwrap();
        let (hidden, expanded) = menu(&g, name);
        assert_eq!(hidden, actions);
        assert!(expanded <= 32);
        check_range(&g, card, 8);
    }
}

fn forests(lands: usize) -> (Game, CardId) {
    let (mut g, card) = rhythm();
    for _ in 0..lands {
        put(&mut g, P, "Forest", Zone::Battlefield);
    }
    put(&mut g, P, "Gene Pollinator", Zone::Battlefield);
    let id = put(&mut g, P, "Salvaged Manaworker", Zone::Battlefield);
    g.state.objects[id as usize].tapped = true;
    (g, card)
}

#[test]
fn live_filter_cannot_buy_an_extra_unit() {
    let (mut g, card) = forests(8);
    let (actions, states) = menu(&g, "tapped filter");
    assert!(actions.contains(&Action::AnnounceCast { card }));
    assert!(states <= 32, "expanded {states} states");
    check_range(&g, card, 6);

    for name in ["Brazen Borrower", "Rampart Smasher"] {
        put(&mut g, P.other(), name, Zone::Battlefield);
        let (with_blocker, states) = menu(&g, name);
        assert_eq!(with_blocker, actions);
        assert!(states <= 32, "{name} expanded {states} states");
        check_range(&g, card, 6);
    }
}

fn off_color_lands(lands: usize) -> (Game, CardId) {
    let (mut g, card) = rhythm();
    for i in 0..lands {
        let land = [
            "Blood Crypt",
            "Hallowed Fountain",
            "Steam Vents",
            "Godless Shrine",
            "Watery Grave",
            "Darkslick Shores",
            "Inspiring Vantage",
            "Swamp",
        ][i % 8];
        put(&mut g, P, land, Zone::Battlefield);
    }
    (g, card)
}

fn check_grouped(g: &Game, card: CardId, x: u32, expected: bool) {
    let (world, goal) = rhythm_funding(g, card, x);
    TEST_PAYMENT_PROJECTIONS.set(0);
    let actual = world.reachable(&goal);
    let states = TEST_PAYMENT_PROJECTIONS.get();
    assert_eq!(actual, expected);
    assert!(states <= 1, "{states} projected plans for X = {x}");
}

#[test]
fn shared_partners_must_each_be_eligible_creatures() {
    for n in [4, 8, 16, 32, 64] {
        let (mut g, card) = off_color_lands(n);
        let drums = [(); 2].map(|_| put(&mut g, P, "Springleaf Drum", Zone::Battlefield));
        let helper = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        g.state.objects[helper as usize].summoning_sick = true;
        check_grouped(&g, card, 0, false);
        let other = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        // Even two available partners do not make a Drum independent.
        check_grouped(&g, card, n as u32, false);
        for (drum, target) in drums.into_iter().zip([helper, other]) {
            // Summoning sickness does not prevent paying another source's cost.
            require_green(&mut g, card, drum, 0);
            let object = g.object_ref(target);
            apply_both(&mut g, Action::ChooseAdditionalCost { object });
            pay(&mut g);
            assert!(g.object_view(target).tapped);
        }
        check_grouped(&g, card, n as u32, true);
    }
}

#[test]
fn shared_life_pays_only_one_colored_tap_per_point() {
    for n in [4, 8, 16, 32, 64] {
        let (mut g, card) = off_color_lands(n);
        for _ in 0..2 {
            put(&mut g, P, "Starting Town", Zone::Battlefield);
        }
        g.state.players[P.index()].life = 1;
        check_grouped(&g, card, 0, false);
        g.state.players[P.index()].life = 2;
        check_grouped(&g, card, n as u32, true);
        // The free colorless mode still works alongside a single paid tap.
        g.state.players[P.index()].life = 1;
        put(&mut g, P, "Forest", Zone::Battlefield);
        check_grouped(&g, card, n as u32 + 1, true);
    }
}

#[test]
fn shared_life_reserves_the_full_cost_of_each_activation() {
    for n in [4, 8, 16, 32, 64] {
        for (second, needed) in [("Myr Convert", 4), ("Starting Town", 3)] {
            let (mut g, card) = off_color_lands(n);
            put(&mut g, P, "Myr Convert", Zone::Battlefield);
            put(&mut g, P, second, Zone::Battlefield);
            for life in 2..needed {
                g.state.players[P.index()].life = life;
                check_grouped(&g, card, 0, false);
            }
            g.state.players[P.index()].life = needed;
            check_grouped(&g, card, n as u32, true);
        }
    }
}

#[test]
fn graveyard_replacement_requires_two_actual_manual_activations() {
    let (mut g, card) = rhythm();
    let tenders = [(); 2].map(|_| put(&mut g, P, "Molt Tender", Zone::Battlefield));
    let fuel = put(&mut g, P, "Forest", Zone::Graveyard);
    let (world, goal) = rhythm_funding(&g, card, 0);
    assert!(!world.reachable(&goal));

    // The test replacement keeps the card in the graveyard. A second
    // activation has to use the actual post-payment object inventory.
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            zone_replacements::TEST_PREVENT_ZONE_MOVE.set(None);
        }
    }
    let _reset = Reset;
    zone_replacements::TEST_PREVENT_ZONE_MOVE.set(Some(g.object_ref(fuel)));
    let (world, goal) = rhythm_funding(&g, card, 0);
    assert!(!world.reachable(&goal));
    for source in tenders {
        require_green(&mut g, card, source, 1);
        let object = g.object_ref(fuel);
        apply_both(&mut g, Action::ChooseAdditionalCost { object });
        pay(&mut g);
        assert_eq!(g.object_view(fuel).zone, Zone::Graveyard);
    }
    assert_eq!(g.state.players[P.index()].mana[4], 2);
    check_grouped(&g, card, 0, true);
}

fn competing(lands: usize) -> (Game, CardId) {
    let (mut g, card) = off_color_lands(lands);
    for _ in 0..2 {
        put(&mut g, P, "Molt Tender", Zone::Battlefield);
    }
    put(&mut g, P, "Forest", Zone::Graveyard);
    (g, card)
}

#[test]
fn two_green_symbols_need_two_distinct_exiles() {
    let (mut g, card) = competing(8);
    let (actions, states) = menu(&g, "one exile");
    assert!(!actions.contains(&Action::AnnounceCast { card }));
    assert_eq!(states, 0);
    // More recipients for the same one card do not create more
    // distinct costs to try, even on a crowded battlefield.
    let mut crowded = g.clone();
    for _ in 0..30 {
        put(&mut crowded, P, "Molt Tender", Zone::Battlefield);
    }
    use rustmage_core::engine::funding::planner::units::TEST_UNIT_ALLOCATIONS;
    TEST_UNIT_ALLOCATIONS.set(0);
    let (actions, states) = menu(&crowded, "one exile for 32 sources");
    assert!(!actions.contains(&Action::AnnounceCast { card }));
    assert_eq!(states, 0);
    assert!(TEST_UNIT_ALLOCATIONS.get() <= 2);

    put(&mut g, P, "Mountain", Zone::Graveyard);
    let (actions, states) = menu(&g, "two exiles");
    assert!(!actions.contains(&Action::AnnounceCast { card }));
    assert_eq!(states, 0);
    let mut tenders = Vec::new();
    for a in actions {
        if let Action::AnnounceMana {
            card: source,
            ability: 1,
            production: [0, 0, 0, 0, 1, 0],
            ..
        } = a
        {
            tenders.push(source);
        }
    }
    assert_eq!(tenders.len(), 2);
    for source in tenders {
        require_green(&mut g, card, source, 1);
        choose(&mut g, |a| matches!(a, Action::ChooseAdditionalCost { .. }));
        pay(&mut g);
    }
    assert_eq!(g.state.players[P.index()].mana[4], 2);
    check_range(&g, card, 8);
}

// Compare real raw and indexed branches at the same revision, including
// the player's view after restoring the branch point.
fn apply_both(g: &mut Game, action: Action) {
    let before = g.snapshot();
    let view = g.observe(P);
    assert!(g.observe(P.other()).actions.is_empty());
    let i = view
        .actions
        .iter()
        .position(|a| *a == action)
        .unwrap_or_else(|| panic!("missing {action:?} in {:?}", view.actions));
    let mut indexed = g.clone();
    indexed.apply_index(P, view.revision, i).unwrap();
    act(g, action);
    assert_eq!(g.snapshot(), indexed.snapshot());
    indexed.restore(&before).unwrap();
    assert_eq!(indexed.snapshot(), before);
    assert_eq!(indexed.observe(P).actions, view.actions);
}

fn automatic(g: &mut Game) -> AutoTapResult {
    let v = g.observe(P);
    g.auto_pay_mana(
        P,
        v.revision,
        v.attempt.unwrap().attempt_id,
        &AutoTapOptions::default(),
    )
    .unwrap()
}

fn require_green(g: &mut Game, card: CardId, source: CardId, ability: u16) {
    let cast = Action::AnnounceCast { card };
    assert!(g.scalar_x_intervals(P, card).intervals.is_empty());
    assert!(!g.legal_actions().contains(&cast));
    reject(g, cast);
    apply_both(
        g,
        Action::AnnounceMana {
            card: source,
            ability,
            counter_payment: Default::default(),
            production: [0, 0, 0, 0, 1, 0],
        },
    );
}

fn finish_rhythm(g: &mut Game, card: CardId) {
    if g.state.announcing.is_none() {
        check_range(g, card, 0);
        apply_both(g, Action::AnnounceCast { card });
        reject(g, Action::ChooseX { value: 1 });
        apply_both(g, Action::ChooseX { value: 0 });
    }
    assert_eq!(automatic(g).status, AutoTapStatus::Completed);
    assert_eq!(g.object_view(card).zone, Zone::Stack);
    assert_eq!(g.state.stack.last().unwrap().x, Some(0));
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
}

#[test]
fn complex_mana_must_be_generated_before_proposing_a_spell() {
    for name in ["Molt Tender", "Gene Pollinator", "Salvaged Manaworker"] {
        let (mut g, card) = rhythm();
        let forest = put(&mut g, P, "Forest", Zone::Battlefield);
        let fuel = put(&mut g, P, "Mountain", Zone::Graveyard);
        let source = put(&mut g, P, name, Zone::Battlefield);
        if name == "Gene Pollinator" {
            put(&mut g, P, "Swamp", Zone::Battlefield);
        }
        if name == "Salvaged Manaworker" {
            g.state.players[P.index()].mana[5] = 1;
        }

        let (actions, expansions) = menu(&g, name);
        let cast = Action::AnnounceCast { card };
        assert!(!actions.contains(&cast), "{name} is manual");
        assert_eq!(expansions, 0);
        reject(&mut g, cast.clone());
        let green = [0, 0, 0, 0, 1, 0];
        let manual = actions.iter().find(|action| matches!(**action,
            Action::ActivateMana { card, production, .. } | Action::AnnounceMana { card, production, .. }
            if card == source && production == green)).unwrap_or_else(||panic!("missing manual {name} in {actions:?}")).clone();

        // Adding a second Forest makes the spell affordable. Protecting
        // the first leaves no automatic way to replace it.
        let mut other = g.clone();
        let second = put(&mut other, P, "Forest", Zone::Battlefield);
        apply_both(&mut other, cast.clone());
        apply_both(&mut other, Action::ChooseX { value: 0 });
        reject(&mut other, manual.clone());
        let revision = other.revision();
        let id = other.attempt_view(P).unwrap().attempt_id;
        let options = AutoTapOptions {
            allow_treasure: true,
            allow_life_payment: true,
            protected_sources: vec![other.object_ref(forest)],
            ..Default::default()
        };
        let before = other.snapshot();
        let report = other.auto_pay_mana(P, revision, id, &options).unwrap();
        assert!(report.actions.is_empty(), "{name}: {report:?}");
        assert_eq!(other.snapshot(), before);
        assert_eq!(other.revision(), revision);

        // Without the protection, a single request uses the two Forests.
        let paid = automatic(&mut other);
        assert_eq!(paid.status, AutoTapStatus::Completed, "{name}: {paid:?}");
        assert!(other.object_view(forest).tapped);
        assert!(other.object_view(second).tapped);
        assert!(!other.object_view(source).tapped);
        assert_eq!(other.object_view(fuel).zone, Zone::Graveyard);
        assert_eq!(other.object_view(card).zone, Zone::Stack);

        if name != "Molt Tender" {
            continue;
        }
        apply_both(&mut g, manual);
        let object = g.object_ref(fuel);
        apply_both(&mut g, Action::ChooseAdditionalCost { object });
        apply_both(&mut g, Action::PayCosts { payment: [0; 6] });
        assert!(g.object_view(source).tapped);
        assert_eq!(g.object_view(fuel).zone, Zone::Exile);
        assert_eq!(g.state.players[P.index()].mana, green);
        apply_both(&mut g, cast);
        apply_both(&mut g, Action::ChooseX { value: 0 });
        finish_rhythm(&mut g, card);
    }
}

#[test]
fn simple_costs_and_triggered_sources_are_usable_after_announcement() {
    for name in ["Starting Town", "Treasure", "Armored Scrapgorger"] {
        let (mut g, card) = rhythm();
        put(&mut g, P, "Forest", Zone::Battlefield);
        put(&mut g, P, "Mountain", Zone::Graveyard);
        let source = if name == "Treasure" {
            spawn(&mut g, P, crate::treasure(), Zone::Battlefield)
        } else {
            put(&mut g, P, name, Zone::Battlefield)
        };
        let (menu, expansions) = menu(&g, name);
        assert!(menu.contains(&Action::AnnounceCast { card }), "{name}");
        assert!(expansions <= 1 + u32::BITS as usize);
        apply_both(&mut g, Action::AnnounceCast { card });
        apply_both(&mut g, Action::ChooseX { value: 0 });
        let before = g.state.players[P.index()].life;
        let id = g.attempt_view(P).unwrap().attempt_id;
        let opts = AutoTapOptions {
            allow_life_payment: true,
            ..Default::default()
        };
        let result = g.auto_pay_mana(P, g.revision(), id, &opts).unwrap();
        assert_eq!(
            result.status,
            AutoTapStatus::Completed,
            "{name}: {result:?}"
        );
        assert_eq!(
            g.state.players[P.index()].life,
            before - i128::from(name == "Starting Town")
        );
        if name == "Treasure" {
            assert_ne!(g.object_view(source).zone, Zone::Battlefield);
        } else {
            assert!(g.object_view(source).tapped);
        }
        if name == "Armored Scrapgorger" {
            // Exile happens when the triggered ability resolves. It is
            // not a cost of producing the mana, unlike Molt Tender.
            assert!(
                g.legal_actions()
                    .iter()
                    .any(|a| matches!(a, Action::ChooseTarget { .. }))
            );
        }
    }
}

#[test]
fn required_exile_is_a_player_choice() {
    let (mut g, card) = rhythm();
    let forest = put(&mut g, P, "Forest", Zone::Battlefield);
    let tender = put(&mut g, P, "Molt Tender", Zone::Battlefield);
    assert!(!g.legal_actions().contains(&Action::AnnounceCast { card }));
    let choices = ["Forest", "Mountain"].map(|name| put(&mut g, P, name, Zone::Graveyard));
    require_green(&mut g, card, tender, 1);
    let wrong_zone = g.object_ref(forest);
    reject(&mut g, Action::ChooseAdditionalCost { object: wrong_zone });
    let checkpoint = g.snapshot();
    let offered = g.legal_actions();
    for id in choices {
        let object = g.object_ref(id);
        apply_both(&mut g, Action::ChooseAdditionalCost { object });
        pay(&mut g);
        for other in choices {
            assert_eq!(
                g.object_view(other).zone,
                if other == id {
                    Zone::Exile
                } else {
                    Zone::Graveyard
                }
            );
        }
        finish_rhythm(&mut g, card);
        g.restore(&checkpoint).unwrap();
        assert_eq!(g.legal_actions(), offered);
    }
}

#[test]
fn pollinator_needs_the_correct_partner() {
    let (mut g, card) = rhythm();
    let forest = put(&mut g, P, "Forest", Zone::Battlefield);
    let swamp = put(&mut g, P, "Swamp", Zone::Battlefield);
    let pollinator = put(&mut g, P, "Gene Pollinator", Zone::Battlefield);
    require_green(&mut g, card, pollinator, 0);
    // The Forest is a legal partner, even though spending it leaves
    // insufficient green to cast Rhythm. The player chooses the partner.
    let mut other = g.clone();
    let tapped = other.object_ref(forest);
    apply_both(&mut other, Action::ChooseAdditionalCost { object: tapped });
    pay(&mut other);
    assert!(other.object_view(forest).tapped);
    assert!(
        !other
            .legal_actions()
            .contains(&Action::AnnounceCast { card })
    );
    let object = g.object_ref(swamp);
    apply_both(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    assert!(g.object_view(swamp).tapped);
    assert!(!g.object_view(forest).tapped);
    finish_rhythm(&mut g, card);
}

#[test]
fn tapped_filter_can_be_required_and_its_input_is_paid_first() {
    let (mut g, card) = rhythm();
    let forest = put(&mut g, P, "Forest", Zone::Battlefield);
    let swamp = put(&mut g, P, "Swamp", Zone::Battlefield);
    assert!(!g.legal_actions().contains(&Action::AnnounceCast { card }));
    let worker = put(&mut g, P, "Salvaged Manaworker", Zone::Battlefield);
    g.state.objects[worker as usize].tapped = true;
    require_green(&mut g, card, worker, 0);
    apply_both(&mut g, Action::TapMana { card: swamp });
    apply_both(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 1, 0, 0, 0],
        },
    );
    assert!(g.object_view(swamp).tapped);
    assert!(!g.object_view(forest).tapped);
    finish_rhythm(&mut g, card);
}

#[test]
fn activation_only_mana_can_pay_for_conversion_but_not_the_spell() {
    let (mut g, card) = rhythm();
    let processor = put(&mut g, P, "Isolinear Processor", Zone::Battlefield);
    put(&mut g, P, "Forest", Zone::Battlefield);
    let worker = put(&mut g, P, "Salvaged Manaworker", Zone::Battlefield);
    g.state.objects[worker as usize].tapped = true;

    // Test both a future output and a restricted lot already in the pool.
    for floated in [false, true] {
        if floated {
            apply_both(
                &mut g,
                Action::ActivateMana {
                    card: processor,
                    ability: 0,
                    payment: [0; 6],
                    counter_payment: Default::default(),
                    production: [0, 0, 0, 0, 0, 1],
                },
            );
        }
        let (world, mut goal) = rhythm_funding(&g, card, 0);
        assert!(!world.reachable(&goal));
        let mut converted = g.clone();
        let green = [0, 0, 0, 0, 1, 0];
        if !floated {
            require_green(&mut converted, card, worker, 0);
            apply_both(
                &mut converted,
                Action::ActivateMana {
                    card: processor,
                    ability: 0,
                    payment: [0; 6],
                    counter_payment: Default::default(),
                    production: [0, 0, 0, 0, 0, 1],
                },
            );
            apply_both(
                &mut converted,
                Action::PayCosts {
                    payment: [0, 0, 0, 0, 0, 1],
                },
            );
        } else {
            apply_both(
                &mut converted,
                Action::ActivateMana {
                    card: worker,
                    ability: 0,
                    payment: [0, 0, 0, 0, 0, 1],
                    counter_payment: Default::default(),
                    production: green,
                },
            );
        }
        finish_rhythm(&mut converted, card);
        goal.required[4] = 1;
        goal.generic = 1;
        // The Processor cannot pay this spell. Once the filter has been
        // used, it cannot turn the Processor's mana into a second unit.
        let mut used = g.clone();
        used.state.objects[worker as usize].used_abilities = 1;
        let (without_filter, _) = rhythm_funding(&used, card, 0);
        assert!(!without_filter.reachable(&goal));
    }
}

#[test]
fn a_converter_spends_the_unreserved_color_of_floating_mana() {
    for color in [0, 1, 2, 3, 5] {
        let (mut g, card) = rhythm();
        let worker = put(&mut g, P, "Salvaged Manaworker", Zone::Battlefield);
        g.state.objects[worker as usize].tapped = true;
        g.state.players[P.index()].mana[4] = 1;
        g.state.players[P.index()].mana[color] = 1;
        let (world, goal) = rhythm_funding(&g, card, 0);
        TEST_PAYMENT_PROJECTIONS.set(0);
        assert!(!world.reachable(&goal));
        assert_eq!(TEST_PAYMENT_PROJECTIONS.get(), 0, "color {color}");
        let mut payment = [0; 6];
        payment[color] = 1;
        apply_both(
            &mut g,
            Action::ActivateMana {
                card: worker,
                ability: 0,
                payment,
                counter_payment: Default::default(),
                production: [0, 0, 0, 0, 1, 0],
            },
        );
        assert_eq!(g.state.players[P.index()].mana, [0, 0, 0, 0, 2, 0]);
        finish_rhythm(&mut g, card);
    }
}

fn floated_nongeneric() -> (Game, CardId) {
    let (mut g, card) = rhythm();
    let jegantha = put(&mut g, P, "Jegantha, the Wellspring", Zone::Battlefield);
    apply_both(
        &mut g,
        Action::ActivateMana {
            card: jegantha,
            ability: 0,
            payment: [0; 6],
            counter_payment: Default::default(),
            production: [1, 1, 1, 1, 1, 0],
        },
    );
    (g, card)
}

#[test]
fn shared_nongeneric_pool_still_requires_enough_generic_mana() {
    let (mut g, card) = floated_nongeneric();
    let forest = put(&mut g, P, "Forest", Zone::Battlefield);
    apply_both(&mut g, Action::TapMana { card: forest });
    for _ in 0..3 {
        put(&mut g, P, "Swamp", Zone::Battlefield);
    }
    // WUBRG and one ordinary green meet the gross count for X = 4.
    // Only the three Swamps can pay generic after both greens are spent.
    check_grouped(&g, card, 4, false);
    check_grouped(&g, card, 3, true);
}

#[test]
fn nongeneric_lots_cannot_fund_a_generic_symbol_or_conversion() {
    let (mut g, card) = floated_nongeneric();
    let worker = put(&mut g, P, "Salvaged Manaworker", Zone::Battlefield);
    g.state.objects[worker as usize].tapped = true;
    assert!(!g.legal_actions().contains(&Action::AnnounceCast { card }));
    put(&mut g, P, "Forest", Zone::Battlefield);
    check_range(&g, card, 0);
}

#[test]
fn unpayable_first_witness_does_not_hide_a_legal_payment() {
    // All three green sources share an allocation class. The first
    // cannot tap for mana. The two Forests can still pay GG.
    let (mut g, card) = rhythm();
    let elf = put(&mut g, P, "Llanowar Elves", Zone::Battlefield);
    g.state.objects[elf as usize].summoning_sick = true;
    put(&mut g, P, "Forest", Zone::Battlefield);
    assert!(!g.legal_actions().contains(&Action::AnnounceCast { card }));
    put(&mut g, P, "Forest", Zone::Battlefield);
    check_range(&g, card, 0);
    apply_both(&mut g, Action::AnnounceCast { card });
    apply_both(&mut g, Action::ChooseX { value: 0 });
    finish_rhythm(&mut g, card);
    assert!(!g.object_view(elf).tapped);
}

// Independent, small-fixture oracle. Apply each printed simple source at
// most once. These fixtures have no output replacement or triggered mana.
// In particular neither a converter nor an external cost can join the pool.
fn pools(world: &FundingState<'_>, goal: &FundingGoal) -> BTreeSet<[u128; 6]> {
    let mut states = BTreeSet::from([(world.mana, world.life)]);
    let mut by_source = vec![Vec::new(); world.resources.len()];
    for m in world.action_moves(goal) {
        let r = &world.resources[m.resource];
        let life = m
            .ability
            .map_or(0, |index| r.object.card.activation(index).cost.life);
        by_source[m.resource].push((m.production, life));
    }
    for source in by_source {
        if source.is_empty() {
            continue;
        }
        let prior = states.clone();
        for (pool, life) in prior {
            for &(mana, cost) in &source {
                if life >= i128::from(cost) {
                    states.insert((
                        std::array::from_fn(|i| pool[i] + u128::from(mana[i])),
                        life - i128::from(cost),
                    ));
                }
            }
        }
    }
    states.into_iter().map(|(mana, _)| mana).collect()
}

// Nondecreasing multisets of up to three symbols. Six is generic, and
// seven pads shorter costs without creating any duplicate comparisons.
fn demands() -> Vec<([u32; 6], u32)> {
    let mut costs = Vec::new();
    for first in 0..7 {
        for second in first..=7 {
            for third in second..=7 {
                let mut need = [0; 8];
                for i in [first, second, third] {
                    need[i] += 1;
                }
                costs.push((std::array::from_fn(|i| need[i]), need[6]));
            }
        }
    }
    costs
}

fn compare_payments(g: &Game, card: CardId, costs: &[([u32; 6], u32)], label: &str) {
    let (world, mut goal) = rhythm_funding(g, card, 0);
    let reachable = pools(&world, &goal);
    for &(required, generic) in costs {
        goal.required = required;
        goal.generic = generic;
        let total = u128::from(generic + required.into_iter().sum::<u32>());
        let expected = reachable.iter().any(|pool| {
            pool.iter()
                .zip(required)
                .all(|(&n, cost)| n >= u128::from(cost))
                && pool.iter().sum::<u128>() >= total
        });
        assert_eq!(world.reachable(&goal), expected, "{label} {goal:?}");
    }
}

#[test]
fn grouped_proofs_match_exhaustive_legal_payments() {
    let costs = demands();
    assert_eq!(costs.len(), 119);
    for land in [None, Some("Wastes"), Some("Blooming Marsh"), Some("Forest")] {
        for (tenders, fuel) in [(0, 0), (1, 0), (1, 1), (2, 1), (2, 2)] {
            for (paired, filter) in [(true, None), (false, Some(true)), (true, Some(false))] {
                let actor = if paired { P } else { P.other() };
                let mut g = scenario(actor);
                g.state.players[actor.index()].mana = [0; 6];
                let card = put(&mut g, actor, "Nature's Rhythm", Zone::Hand);
                if let Some(name) = land {
                    put(&mut g, actor, name, Zone::Battlefield);
                }
                if paired {
                    put(&mut g, actor, "Gene Pollinator", Zone::Battlefield);
                }
                if let Some(tapped) = filter {
                    let id = put(&mut g, actor, "Salvaged Manaworker", Zone::Battlefield);
                    g.state.objects[id as usize].tapped = tapped;
                }
                for _ in 0..tenders {
                    put(&mut g, actor, "Molt Tender", Zone::Battlefield);
                }
                for _ in 0..fuel {
                    put(&mut g, actor, "Swamp", Zone::Graveyard);
                }
                let label = format!(
                    "{land:?} tenders={tenders} fuel={fuel} paired={paired} filter={filter:?}"
                );
                compare_payments(&g, card, &costs, &label);
            }
        }
    }

    // Vary the price of a simple tap alongside external costs that must remain manual.
    for (lives, cards) in [
        (
            1..=2,
            [
                "Starting Town",
                "Starting Town",
                "Wastes",
                "Salvaged Manaworker",
            ],
        ),
        (
            1..=2,
            [
                "Starting Town",
                "Starting Town",
                "Gene Pollinator",
                "Springleaf Drum",
            ],
        ),
        (
            2..=4,
            ["Myr Convert", "Myr Convert", "Wastes", "Springleaf Drum"],
        ),
        (
            1..=4,
            [
                "Myr Convert",
                "Starting Town",
                "Swamp",
                "Salvaged Manaworker",
            ],
        ),
        (
            1..=1,
            ["Springleaf Drum", "Springleaf Drum", "Bear Cub", "Wastes"],
        ),
        (
            1..=1,
            [
                "Springleaf Drum",
                "Citanul Stalwart",
                "Bear Cub",
                "Springleaf Drum",
            ],
        ),
        (
            1..=1,
            [
                "Citanul Stalwart",
                "Gene Pollinator",
                "Molt Tender",
                "Wastes",
            ],
        ),
    ] {
        for life in lives {
            let (mut g, card) = rhythm();
            g.state.players[P.index()].life = life;
            for name in cards {
                put(&mut g, P, name, Zone::Battlefield);
            }
            put(&mut g, P, "Swamp", Zone::Graveyard);
            compare_payments(&g, card, &costs, &format!("{cards:?} life={life}"));
        }
    }
}

#[test]
fn growth_with_ordinary_sources_does_not_enumerate_tap_orders() {
    use rustmage_core::engine::funding::planner::units::{TEST_UNIT_ALLOCATIONS, TEST_UNIT_STEPS};
    for lands in [8, 16, 32, 64] {
        for (label, (g, card), maximum) in [
            ("dormant", with_dormant_tender(mixed(lands)), Some(lands)),
            ("filter", forests(lands), Some(lands - 2)),
            ("shared", competing(lands), None),
        ] {
            TEST_UNIT_STEPS.set(0);
            TEST_UNIT_ALLOCATIONS.set(0);
            let (actions, expanded) = menu(&g, label);
            let steps = TEST_UNIT_STEPS.get();
            let allocations = TEST_UNIT_ALLOCATIONS.get();
            eprintln!("  lands={lands} allocations={allocations} inspected={steps}");
            assert!(expanded <= allocations, "{label} {lands}");
            // One check for zero and one per bit of a u32 X. The board's
            // size may increase the rows in each check, never the probe cap.
            // The priority menu separately prices Manaworker's own activation.
            let probes = usize::from(label == "filter") + 1 + u32::BITS as usize;
            assert!(
                allocations <= probes && steps <= probes * (lands + 4),
                "{label} {lands} {allocations} checks, {steps} rows"
            );
            assert_eq!(
                actions.contains(&Action::AnnounceCast { card }),
                maximum.is_some()
            );
            if let Some(maximum) = maximum {
                check_range(&g, card, maximum as u32);
            }
        }
    }
}
