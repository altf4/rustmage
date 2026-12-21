//! Regression traces from issue #684 and exact fixed-world pruning witnesses.
#[path = "support/iko.rs"]
mod iko;
mod support;

use rustmage as _;
use rustmage_core::cards::{Card, Counters, EntryChoiceValue};
use rustmage_core::engine::funding::{FundingGoal, FundingState};
use rustmage_core::engine::*;
use rustmage_core::protocol::{Request, Session};
use std::collections::HashSet;
use support::*;

const FOOD: Card = Card::from_catalogue_id(5246);

#[test]
fn projected_payments_keep_order_and_stop_at_the_first_witness() {
    let mut seen = Vec::new();
    // Reserve one white, then pay two generic. The speculative pool may
    // exceed concrete storage, and must not be expanded unit by unit.
    let accepted = funding::visit_funding_payments(
        [u128::MAX, 1, 1, 0, 0, 0],
        [1, 0, 0, 0, 0, 0],
        2,
        |paid| {
            seen.push(paid);
            paid[0] == 2
        },
    );
    assert!(accepted);
    assert_eq!(seen, [[1, 1, 1, 0, 0, 0], [2, 0, 1, 0, 0, 0]]);
}

fn replay(trace: &str) -> Observation {
    let mut rows = trace
        .lines()
        .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap());
    let mut session =
        Session::new(serde_json::from_value(rows.next().unwrap()["arguments"].clone()).unwrap())
            .unwrap();
    let mut last = None;
    for (index, row) in rows.enumerate() {
        let request: Request = serde_json::from_value(row["request"].clone()).unwrap();
        let response = session.request(request);
        assert!(
            response.error.is_none(),
            "request {index}: {:?}",
            response.error
        );
        last = response.observation;
    }
    last.unwrap()
}

#[test]
fn captured_enigma_observation_completes() {
    let observed = replay(include_str!("fixtures/affordability/enigma-requests.jsonl"));
    assert_eq!(
        (observed.turn, observed.step, observed.active),
        (12, Step::Main1, Player::P0)
    );
    assert!(
        observed
            .objects
            .iter()
            .any(|o| o.name == "The Enigma Jewel" && o.zone == Zone::Battlefield && !o.tapped)
    );
    assert_eq!(
        observed
            .objects
            .iter()
            .filter(|o| o.zone == Zone::Battlefield
                && o.controller == Player::P0
                && o.card.effect() == rustmage_core::cards::Effect::Land)
            .count(),
        5
    );
}

#[test]
fn captured_groves_bounty_x_probes_complete() {
    replay(include_str!(
        "fixtures/affordability/groves-bounty-requests.jsonl"
    ));
}

fn announce(jewel: CardId) -> Action {
    Action::AnnounceActivate {
        card: jewel,
        ability: 1,
        counter_payment: Counters::default(),
    }
}

fn craft_position(p: Player, islands: usize) -> (Game, CardId) {
    let mut game = scenario(p);
    let jewel = put(&mut game, p, "The Enigma Jewel", Zone::Battlefield);
    for _ in 0..islands {
        put(&mut game, p, "Island", Zone::Battlefield);
    }
    for name in [
        "Braided Net",
        "Cryogen Relic",
        "Repurposing Bay",
        "The Mind Stone",
    ] {
        put(&mut game, p, name, Zone::Graveyard);
    }
    let snare = put(&mut game, p, "Perilous Snare", Zone::Battlefield);
    let captive = put(&mut game, p.other(), "Island", Zone::Exile);
    game.state.exile_links.push(ExileLink {
        ability_origin: None,
        source: game.object_ref(snare),
        exiled: game.object_ref(captive),
        return_zone: Zone::Battlefield,
    });
    (game, jewel)
}

#[test]
fn craft_mana_shortfall_is_pruned_before_any_search_expansion() {
    for p in [Player::P0, Player::P1] {
        let (mut game, jewel) = craft_position(p, 5);
        let mut rejected = game.clone();
        rejected.state.players[p.index()].mana = [0; 6];
        reject(&mut rejected, announce(jewel));
        // Enter the actual ordered cost context, then expose its mana shortfall.
        act(&mut game, announce(jewel));
        act(&mut game, Action::BeginOrderedCosts);
        game.state.players[p.index()].mana = [0; 6];
        let a = game.state.announcing.as_ref().unwrap();
        let goal = game.funding_goal(a);
        let mut world = FundingState::from_game(&game, &goal);
        world.set_cost_context(Some(a));
        let mut visited = HashSet::new();
        assert!(world.fixed_mana_cannot_pay(&goal));
        assert!(!world.reachable(&goal, &mut visited));
        assert!(
            visited.is_empty(),
            "negative craft requires no expanded states"
        );
        let before = game.snapshot();
        game.legal_actions();
        assert_eq!(game.snapshot(), before);
    }
}

#[test]
fn jewel_restricted_mana_keeps_a_payable_craft_and_owned_branches() {
    for p in [Player::P0, Player::P1] {
        let (mut game, jewel) = craft_position(p, 7);
        game.state.players[p.index()].mana = [0; 6];
        let action = announce(jewel);
        let saved = game.snapshot();
        let actions = game.legal_actions();
        let index = actions.iter().position(|a| *a == action).unwrap();
        let mut raw = game.clone();
        let mut indexed = game.clone();
        drop(game);
        act(&mut raw, action);
        indexed.apply_index(p, indexed.revision(), index).unwrap();
        assert_eq!(raw.snapshot(), indexed.snapshot());
        for branch in [&mut raw, &mut indexed] {
            act(
                branch,
                Action::ActivateMana {
                    card: jewel,
                    ability: 0,
                    payment: [0; 6],
                    counter_payment: Counters::default(),
                    production: [0, 0, 0, 0, 0, 2],
                },
            );
            let islands = branch
                .state
                .objects
                .iter()
                .enumerate()
                .filter(|(_, o)| {
                    o.zone == Zone::Battlefield && o.card == rustmage_core::cards::Card::Island
                })
                .map(|(id, _)| id as CardId)
                .collect::<Vec<_>>();
            for card in islands {
                act(branch, Action::TapMana { card });
            }
            assert_eq!(branch.state.players[p.index()].mana, [0, 7, 0, 0, 0, 2]);
            act(branch, Action::BeginOrderedCosts);
            choose_clause(branch, CastCostClause::Mana);
            pay(branch);
            choose_clause(branch, CastCostClause::Additional);
            let materials = branch
                .state
                .objects
                .iter()
                .enumerate()
                .filter(|(_, o)| o.zone == Zone::Graveyard)
                .map(|(id, _)| id as CardId)
                .collect::<Vec<_>>();
            assert_eq!(materials.len(), 4);
            for card in materials {
                act(
                    branch,
                    Action::ChooseAdditionalCost {
                        object: branch.object_ref(card),
                    },
                );
            }
            act(branch, Action::FinishCraftMaterials);
            choose_clause(branch, CastCostClause::CraftSource);
            settle(branch);
            assert_eq!(
                branch.object_view(jewel).card.name(),
                "Locus of Enlightenment"
            );
            assert_eq!(
                branch.crafted_exiled_cards(branch.object_ref(jewel)).len(),
                4
            );
            assert_eq!(branch.state.players[p.index()].mana, [0; 6]);
        }
        assert_eq!(raw.snapshot(), indexed.snapshot());
        raw.restore(&saved).unwrap();
        assert_eq!(raw.snapshot(), saved);
        assert_eq!(raw.legal_actions(), actions);
    }
}

fn choose_clause(game: &mut Game, clause: CastCostClause) {
    let index = game
        .observe(game.actor().unwrap())
        .cast_costs
        .unwrap()
        .clauses
        .iter()
        .position(|r| r.clause == clause && !r.paid)
        .unwrap() as u16;
    act(game, Action::ChooseCastCost { clause: index });
}

#[test]
fn craft_retains_linked_source_and_attachment_fallbacks() {
    for p in [Player::P0, Player::P1] {
        for attached in [false, true] {
            let (mut game, jewel) = craft_position(p, 5);
            let material = put(&mut game, p, "Braided Net", Zone::Battlefield);
            if attached {
                let equipment = put(&mut game, p, "Stalactite Dagger", Zone::Battlefield);
                let creature = put(&mut game, p, "Llanowar Elves", Zone::Battlefield);
                assert!(
                    game.attach_equipment(game.object_ref(equipment), game.object_ref(creature))
                );
            } else {
                let captive = put(&mut game, p, "Forest", Zone::Exile);
                game.state.exile_links.push(ExileLink {
                    ability_origin: None,
                    source: game.object_ref(material),
                    exiled: game.object_ref(captive),
                    return_zone: Zone::Battlefield,
                });
            }
            act(&mut game, announce(jewel));
            act(&mut game, Action::BeginOrderedCosts);
            game.state.players[p.index()].mana = [0; 6];
            let a = game.state.announcing.as_ref().unwrap();
            let goal = game.funding_goal(a);
            let mut world = FundingState::from_game(&game, &goal);
            world.set_cost_context(Some(a));
            if !attached {
                assert!(world.fixed_mana_link_can_return(&goal, game.object_ref(material)));
            }
            assert!(!world.fixed_mana_cannot_pay(&goal));
        }
    }
}

// Assisted Hartford seed 5, turn 22. Exiling the Starcage as material
// returns a mana source only after the mana ability window has closed.
#[test]
fn hartford_linked_craft_cannot_tap_a_late_return() {
    use rustmage_core::engine::funding::cast_cost_planning::TEST_CRAFT_GROUP_PROJECTIONS as GROUPS;
    use rustmage_core::engine::funding::planner::TEST_FUNDING_EXPANSIONS;
    let p = Player::P1;
    let (mut g, jewel) = craft_position(p, 4);
    g.state.players[p.index()].mana = [0; 6];
    let cage = put(&mut g, p, "Pinnacle Starcage", Zone::Battlefield);
    let stone = put(&mut g, p, "The Mind Stone", Zone::Exile);
    g.state.exile_links.push(ExileLink {
        ability_origin: None,
        source: g.object_ref(cage),
        exiled: g.object_ref(stone),
        return_zone: Zone::Battlefield,
    });
    let offered = |game: &Game| {
        game.visit_activations(jewel, p, true, &mut |action| action == announce(jewel))
    };
    let passage = |game: &mut Game, player| {
        let id = put(game, player, "Multiversal Passage", Zone::Battlefield);
        game.set_entry_value(
            game.object_ref(id),
            EntryChoiceValue::BasicLandType(rustmage_core::cards::BasicLandType::Forest),
        );
    };
    // The opponent's chosen basic type suppresses the Passage's printed
    // abilities. It cannot change the payer's available taps.
    let mut opposing = g.clone();
    passage(&mut opposing, p.other());
    for base in [g, opposing] {
        let mut own = base.clone();
        passage(&mut own, p);
        // Include the one-short position with five Islands and a Passage.
        // Choosing a type on entry cannot give a land two separate taps.
        for (mut game, first) in [(base, 4), (own, 5)] {
            for lands in first..=6 {
                let saved = game.snapshot();
                TEST_FUNDING_EXPANSIONS.set(0);
                GROUPS.set(0);
                let start = std::time::Instant::now();
                assert!(!offered(&game));
                let states = TEST_FUNDING_EXPANSIONS.get();
                eprintln!(
                    "linked craft {lands} lands {:?} states={states}",
                    start.elapsed()
                );
                assert_eq!(game.snapshot(), saved);
                assert_eq!(states, 0);
                assert_eq!(GROUPS.get(), 0);
                put(&mut game, p, "Island", Zone::Battlefield);
            }
            // Seven lands and the Jewel itself fund the activation.
            assert!(offered(&game));
        }
    }
}

#[test]
fn a_mana_sacrifice_can_return_a_source_before_ordered_craft() {
    let p = Player::P0;
    let (mut g, jewel) = craft_position(p, 5);
    g.state.players[p.index()].mana = [0; 6];
    let source = put(&mut g, p, "Goldhound", Zone::Battlefield);
    let captive = put(&mut g, p, "The Mind Stone", Zone::Exile);
    g.state.exile_links.push(ExileLink {
        ability_origin: None,
        source: g.object_ref(source),
        exiled: g.object_ref(captive),
        return_zone: Zone::Battlefield,
    });
    // The Goldhound sacrifice produces the eighth mana and returns the
    // Stone during funding. It can legally tap for the ninth mana.
    let saved = g.snapshot();
    assert!(g.visit_activations(jewel, p, true, &mut |action| action == announce(jewel)));
    assert_eq!(g.snapshot(), saved);
}

#[test]
fn life_paying_tap_sources_bound_repeated_negative_x_probes() {
    for p in [Player::P0, Player::P1] {
        let mut game = scenario(p);
        for _ in 0..3 {
            put(&mut game, p, "Starting Town", Zone::Battlefield);
        }
        for _ in 0..2 {
            let land = put(&mut game, p, "Multiversal Passage", Zone::Battlefield);
            game.set_entry_value(
                game.object_ref(land),
                rustmage_core::cards::EntryChoiceValue::BasicLandType(
                    rustmage_core::cards::BasicLandType::Forest,
                ),
            );
        }
        put(&mut game, p.other(), "Icetill Explorer", Zone::Battlefield);
        put(&mut game, p, "Elusive Otter", Zone::Battlefield);
        let spell = put(&mut game, p, "Traumatic Critique", Zone::Hand);
        game.state.players[p.index()].mana = [0; 6];
        for generic in [4, 8, 1024, 1 << 23] {
            let goal = FundingGoal {
                actor: p,
                required: [0, 1, 0, 1, 0, 0],
                generic,
                reserve: None,
                source: None,
            };
            let mut world = FundingState::from_game(&game, &goal);
            world.set_purpose(game.spell_mana_purpose_for_card(
                p,
                spell,
                game.state.objects[spell as usize].card,
            ));
            let mut visited = HashSet::new();
            assert!(!world.reachable(&goal, &mut visited));
            assert!(visited.is_empty());
        }
    }
}

// MAT mirrored start, seed 2023063871, after Campus Renovation resolves.
// Niv-Mizzet grants jump-start. All the mana is present, but the hand is empty.
#[test]
fn jump_start_requires_a_discard_even_with_more_than_enough_mana() {
    use rustmage_core::engine::funding::planner::TEST_FUNDING_EXPANSIONS;
    let p = Player::P0;
    let mut g = scenario(p);
    g.state.players[p.index()].mana = [0; 6];
    let spell = put(&mut g, p, "Campus Renovation", Zone::Graveyard);
    let niv = put(&mut g, p, "Niv-Mizzet, Supreme", Zone::Battlefield);
    g.state.objects[niv as usize].tapped = true;
    for _ in 0..3 {
        let aura = put(&mut g, p, "Leyline Immersion", Zone::Battlefield);
        g.state.objects[aura as usize].attached_to = Some(g.object_ref(niv));
    }
    for land in ["Forest", "Plains", "Plains", "Mountain", "Island", "Island"] {
        put(&mut g, p, land, Zone::Battlefield);
    }
    let offered = |game: &Game| {
        game.observe(p)
            .actions
            .iter()
            .any(|a| matches!(a, Action::AnnounceJumpStart { object, .. } if object.card == spell))
    };
    let before = g.snapshot();
    TEST_FUNDING_EXPANSIONS.set(0);
    assert!(!offered(&g));
    let expanded = TEST_FUNDING_EXPANSIONS.get();
    assert_eq!(g.snapshot(), before);
    put(&mut g, p, "Forest", Zone::Hand);
    assert!(offered(&g));
    assert_eq!(expanded, 0);
}

// The lands supply four colors. All three grants share the only tap that
// can produce black. Neither opposing Tazri nor ward grants change that.
#[test]
fn stacked_grants_need_one_live_recipient_for_the_missing_color() {
    let p = Player::P0;
    let mut g = scenario(p);
    g.state.players[p.index()].mana = [0; 6];
    let spell = put(&mut g, p, "Niv-Mizzet, Supreme", Zone::Hand);
    for land in ["Forest", "Plains", "Plains", "Mountain", "Island"] {
        put(&mut g, p, land, Zone::Battlefield);
    }
    put(&mut g, p, "Niv-Mizzet, Supreme", Zone::Battlefield);
    put(&mut g, p, "Coppercoat Vanguard", Zone::Battlefield);
    put(
        &mut g,
        p.other(),
        "Tazri, Stalwart Survivor",
        Zone::Battlefield,
    );
    put(
        &mut g,
        p.other(),
        "Sigarda, Font of Blessings",
        Zone::Battlefield,
    );
    let recipient = put(&mut g, p, "Rocco, Street Chef", Zone::Battlefield);
    for _ in 0..3 {
        let aura = put(&mut g, p, "Leyline Immersion", Zone::Battlefield);
        g.state.objects[aura as usize].attached_to = Some(g.object_ref(recipient));
    }
    for tapped in [true, false] {
        g.state.objects[recipient as usize].tapped = tapped;
        let card = g.state.objects[spell as usize].card;
        let (required, generic) = card.cost();
        let goal = FundingGoal {
            actor: p,
            required,
            generic,
            reserve: None,
            source: None,
        };
        let mut world = FundingState::from_game(&g, &goal);
        world.set_purpose(g.spell_mana_purpose_for_card(p, spell, card));
        let mut visited = HashSet::new();
        assert_eq!(world.reachable(&goal, &mut visited), !tapped);
        if tapped {
            assert!(
                visited.is_empty(),
                "searched {} worlds without black mana",
                visited.len()
            );
        }
    }
}

// Hartford seed 5, turn 15. The opponent's end-step trigger and a
// linked exile cannot affect the payer's seven independent mana taps.
#[test]
fn hartford_seven_taps_reject_unpayable_x_without_search() {
    let p = Player::P0;
    for link in [false, true] {
        for passage in [false, true] {
            let mut game = scenario(p);
            game.state.players[p.index()].mana = [0; 6];
            let spell = put(&mut game, p, "Traumatic Critique", Zone::Hand);
            for name in [
                "Island",
                if passage {
                    "Multiversal Passage"
                } else {
                    "Forest"
                },
                "Riverpyre Verge",
                "Spirebluff Canal",
                "Spirebluff Canal",
                "Steam Vents",
                "Steam Vents",
            ] {
                let land = put(&mut game, p, name, Zone::Battlefield);
                if name == "Multiversal Passage" {
                    game.set_entry_value(
                        game.object_ref(land),
                        EntryChoiceValue::BasicLandType(
                            rustmage_core::cards::BasicLandType::Forest,
                        ),
                    );
                }
            }
            put(&mut game, p.other(), "The Mind Stone", Zone::Battlefield);
            if link {
                let source = put(&mut game, p.other(), "Perilous Snare", Zone::Battlefield);
                let captive = put(&mut game, p, "Hearth Elemental", Zone::Exile);
                game.state.exile_links.push(ExileLink {
                    ability_origin: None,
                    source: game.object_ref(source),
                    exiled: game.object_ref(captive),
                    return_zone: Zone::Battlefield,
                });
            }
            for generic in [5, 6, 1 << 23] {
                let card = game.state.objects[spell as usize].card;
                let goal = FundingGoal {
                    actor: p,
                    required: card.cost().0,
                    generic,
                    reserve: None,
                    source: None,
                };
                let mut world = FundingState::from_game(&game, &goal);
                world.set_purpose(game.spell_mana_purpose_for_card(p, spell, card));
                let mut visited = HashSet::new();
                assert_eq!(world.reachable(&goal, &mut visited), generic == 5);
                if generic > 5 {
                    assert!(
                        visited.is_empty(),
                        "link={link} passage={passage} X={generic} searched {}",
                        visited.len()
                    );
                }
            }
        }
    }
}

#[test]
fn hartford_craft_needs_a_second_artifact_before_tapping_lands() {
    use rustmage_core::engine::funding::planner::TEST_FUNDING_EXPANSIONS;
    let p = Player::P1;
    let mut g = scenario(p);
    g.state.players[p.index()].mana = [0; 6];
    let saw = put(&mut g, p, "Spring-Loaded Sawblades", Zone::Battlefield);
    for name in [
        "Starting Town",
        "Plains",
        "Meticulous Archive",
        "Hallowed Fountain",
    ] {
        put(&mut g, p, name, Zone::Battlefield);
    }
    let passage = put(&mut g, p.other(), "Multiversal Passage", Zone::Battlefield);
    g.set_entry_value(
        g.object_ref(passage),
        EntryChoiceValue::BasicLandType(rustmage_core::cards::BasicLandType::Forest),
    );
    let offers_craft = |game: &Game| {
        game.visit_activations(
            saw,
            p,
            true,
            &mut |a| matches!(a, Action::AnnounceActivate { card, .. } if card == saw),
        )
    };
    let before = g.snapshot();
    TEST_FUNDING_EXPANSIONS.set(0);
    let start = std::time::Instant::now();
    assert!(!offers_craft(&g));
    let count = TEST_FUNDING_EXPANSIONS.get();
    eprintln!(
        "craft without material {:?}, states={count}",
        start.elapsed()
    );
    assert_eq!(g.snapshot(), before);
    assert_eq!(count, 0);
    for zone in [Zone::Battlefield, Zone::Graveyard] {
        let mut alternative = g.clone();
        put(&mut alternative, p, "The Mind Stone", zone);
        assert!(offers_craft(&alternative));
    }
}

#[test]
fn captured_groves_bounty_negative_probe_expands_no_states() {
    let mut rows = include_str!("fixtures/affordability/groves-bounty-requests.jsonl")
        .lines()
        .map(|s| serde_json::from_str::<serde_json::Value>(s).unwrap());
    let mut game =
        Game::new(serde_json::from_value(rows.next().unwrap()["arguments"].clone()).unwrap())
            .unwrap();
    for row in rows.take(725) {
        match serde_json::from_value(row["request"].clone()).unwrap() {
            Request::Step {
                actor,
                revision,
                index,
                viewer,
            } => {
                game.apply_index(actor, revision, index).unwrap();
                game.observe(viewer);
            }
            Request::Act {
                actor,
                action,
                viewer,
                ..
            } => {
                game.apply(actor, action).unwrap();
                game.observe(viewer);
            }
            Request::Observe { viewer } => {
                game.observe(viewer);
            }
            _ => panic!("unexpected request"),
        }
    }
    let goal = FundingGoal {
        actor: Player::P1,
        required: [0, 0, 0, 0, 1, 0],
        generic: 5,
        reserve: None,
        source: None,
    };
    let spell = game
        .state
        .objects
        .iter()
        .position(|o| {
            o.zone == Zone::Hand && o.owner == Player::P1 && o.card.name() == "Elusive Otter"
        })
        .unwrap() as CardId;
    let mut world = FundingState::from_game(&game, &goal);
    world.set_purpose(game.spell_mana_purpose_for_card(
        Player::P1,
        spell,
        rustmage_core::cards::Card::from_name("Grove's Bounty").unwrap(),
    ));
    assert!(world.fixed_mana_cannot_pay(&goal));
    let mut visited = HashSet::new();
    assert!(!world.reachable(&goal, &mut visited));
    assert!(visited.is_empty());
}

fn resolution_mana_candidates(game: &Game, payer: Player) -> Vec<Action> {
    let goal = FundingGoal {
        actor: payer,
        required: [0; 6],
        generic: 3,
        reserve: None,
        source: None,
    };
    let world = FundingState::from_game(game, &goal);
    world
        .action_moves(&goal)
        .iter()
        .map(|step| world.action(step))
        .collect()
}

fn tax_activations(game: &mut Game, payer: Player, name: &str) {
    let chariot = put(game, payer.other(), "Skyseer's Chariot", Zone::Battlefield);
    game.set_entry_value(
        game.object_ref(chariot),
        EntryChoiceValue::CardName(rustmage_core::CardName::from_name(name).unwrap()),
    );
}

#[test]
fn mana_filters_need_an_initial_source_before_trying_nested_payments() {
    let payer = Player::P0;
    let mut game = scenario(payer);
    game.state.players[payer.index()].mana = [0; 6];
    for _ in 0..4 {
        put(&mut game, payer, "Giant's Boulder", Zone::Battlefield);
    }
    // No activation can be first. Reject them before searching permutations
    // of the sources and their output colors.
    assert!(resolution_mana_candidates(&game, payer).is_empty());

    let mut taxed = game.clone();
    tax_activations(&mut taxed, payer, "Giant's Boulder");
    taxed.state.players[payer.index()].mana[5] = 2;
    assert!(resolution_mana_candidates(&taxed, payer).is_empty());

    // An untaxed Cryptex can start the chain only with evidence.
    put(&mut game, payer, "Cryptex", Zone::Battlefield);
    assert!(resolution_mana_candidates(&game, payer).is_empty());
    put(&mut game, payer, "Serra Angel", Zone::Graveyard);
    assert!(!resolution_mana_candidates(&game, payer).is_empty());
}

#[test]
fn unavailable_evidence_prevents_recursive_taxed_mana_search() {
    let payer = Player::P0;
    let mut game = scenario(payer);
    game.state.players[payer.index()].mana = [0, 0, 0, 0, 0, 2];
    tax_activations(&mut game, payer, "Cryptex");
    let taps = [(); 4].map(|_| {
        put(&mut game, payer, "Cryptex", Zone::Battlefield);
        let card = put(&mut game, payer, "Forest", Zone::Battlefield);
        Action::TapMana { card }
    });
    // Extra Forest taps cannot create evidence.
    assert_eq!(resolution_mana_candidates(&game, payer), taps);
}

// The two payment windows come from the ELD constructed games with
// Opportunistic Dragon and Kenrith's Transformation (issue #742).
fn captured_broom(actor: Player) -> Game {
    let mut game = scenario(actor);
    let dragon = put(&mut game, actor, "Opportunistic Dragon", Zone::Hand);
    let broom = put(
        &mut game,
        actor.other(),
        "Sorcerer's Broom",
        Zone::Battlefield,
    );
    // The captured permanent in the original trace is still enchanted.
    let aura = put(
        &mut game,
        actor.other(),
        "Tall as a Beanstalk",
        Zone::Battlefield,
    );
    game.state.objects[aura as usize].attached_to = Some(game.object_ref(broom));
    assert!(game.has_subtype(broom, "Giant"));
    cast(&mut game, dragon, None);
    for _ in 0..2 {
        act(&mut game, Action::Pass);
    }
    iko::aim(&mut game, Target::Card(broom));
    settle(&mut game);
    assert_eq!(game.object_view(broom).controller, actor);
    game.state.players[actor.index()].mana = [0; 6];
    game
}

fn spell_goal(actor: Player, required: [u32; 6], generic: u32) -> FundingGoal {
    FundingGoal {
        actor,
        required,
        generic,
        reserve: None,
        source: None,
    }
}

fn spell_world<'a>(game: &'a Game, card: CardId, goal: &FundingGoal) -> FundingState<'a> {
    let mut world = FundingState::from_game(game, goal);
    world.set_purpose(game.spell_mana_purpose_for_card(
        goal.actor,
        card,
        game.state.objects[card as usize].card,
    ));
    world
}

#[test]
fn stationary_control_and_chosen_mana_prune_unaffordable_x() {
    use rustmage_core::cards::ChoiceColor;
    for p in [Player::P0, Player::P1] {
        let mut game = captured_broom(p);
        put(
            &mut game,
            p.other(),
            "Signpost Scarecrow",
            Zone::Battlefield,
        );
        put(
            &mut game,
            p.other(),
            "Ferocity of the Wilds",
            Zone::Battlefield,
        );
        for _ in 0..4 {
            put(&mut game, p, "Forest", Zone::Battlefield);
        }
        let banner = put(&mut game, p, "Heraldic Banner", Zone::Battlefield);
        game.set_entry_value(
            game.object_ref(banner),
            EntryChoiceValue::Color(ChoiceColor::Green),
        );
        let card = put(&mut game, p, "Steelbane Hydra", Zone::Hand);
        let goal = spell_goal(p, [0, 0, 0, 0, 2, 0], 4);
        let mut visited = HashSet::new();
        assert!(!spell_world(&game, card, &goal).reachable(&goal, &mut visited));
        assert!(visited.is_empty(), "five taps cannot cover X=4 plus GG");
        act(&mut game, Action::AnnounceCast { card });
        reject(&mut game, Action::ChooseX { value: 4 });
        act(&mut game, Action::ChooseX { value: 3 });
    }
}

#[test]
fn one_surplus_mana_pays_for_a_repeatable_filter_only_once() {
    for p in [Player::P0, Player::P1] {
        let mut game = captured_broom(p);
        let source = put(&mut game, p, "Signpost Scarecrow", Zone::Battlefield);
        for _ in 0..4 {
            put(&mut game, p, "Mountain", Zone::Battlefield);
        }
        let card = put(&mut game, p, "Irencrag Feat", Zone::Hand);
        let spell = spell_goal(p, [0, 0, 0, 3, 0, 0], 1);
        let filter = FundingGoal {
            source: Some((
                game.object_ref(source),
                0,
                Counters::default(),
                game.object_view(source).card,
                None,
                ActivationCostRoute::Printed,
            )),
            ..spell_goal(p, [0; 6], 2)
        };
        let red = [0, 0, 0, 1, 0, 0];
        let world = spell_world(&game, card, &spell);
        assert!(
            world.tap_input_deficit(&spell, &filter, red),
            "spending two mana for one leaves only three for Irencrag Feat"
        );
        let action = Action::AnnounceMana {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
            production: red,
        };
        let mut exact = game.clone();
        act(&mut exact, Action::AnnounceCast { card });
        reject(&mut exact, action.clone());
        put(&mut game, p, "Mountain", Zone::Battlefield);
        assert!(!spell_world(&game, card, &spell).tap_input_deficit(&spell, &filter, red));
        act(&mut game, Action::AnnounceCast { card });
        act(&mut game, action);
    }
}

#[test]
fn transformed_creature_does_not_force_hybrid_tap_permutations() {
    for p in [Player::P0, Player::P1] {
        let mut game = scenario(p);
        let bear = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
        let aura = put(&mut game, p, "Kenrith's Transformation", Zone::Hand);
        cast(&mut game, aura, Some(Target::Card(bear)));
        settle(&mut game);
        assert!(game.has_subtype(bear, "Elk"));
        put(&mut game, p.other(), "Gilded Goose", Zone::Battlefield);
        for land in ["Forest", "Forest", "Forest", "Swamp", "Swamp"] {
            put(&mut game, p, land, Zone::Battlefield);
        }
        let card = put(&mut game, p, "Deathless Knight", Zone::Hand);
        game.state.players[p.index()].mana = [0; 6];
        let green = spell_goal(p, [0, 0, 0, 0, 4, 0], 0);
        let mut visited = HashSet::new();
        assert!(!spell_world(&game, card, &green).reachable(&green, &mut visited));
        assert!(visited.is_empty(), "only three green sources");
        act(&mut game, Action::AnnounceCast { card });
        let splits: Vec<_> = game
            .legal_actions()
            .into_iter()
            .filter_map(|a| {
                if let Action::ChooseSpellCost { cost } = a {
                    Some(cost)
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(splits, vec![1, 2]);
    }
}

#[test]
fn opposing_geese_do_not_force_a_search_for_restricted_hybrid_payments() {
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        g.state.players[p.index()].mana = [0; 6];
        let rider = put(&mut g, p, "Resolute Rider", Zone::Battlefield);
        let land = put(&mut g, p, "Tournament Grounds", Zone::Battlefield);
        for name in ["Swamp", "Swamp", "Plains", "Plains", "Plains"] {
            put(&mut g, p, name, Zone::Battlefield);
        }
        let goose = put(&mut g, p.other(), "Gilded Goose", Zone::Battlefield);
        let goal = FundingGoal {
            source: Some((
                g.object_ref(rider),
                1,
                Counters::default(),
                g.object_view(rider).card,
                None,
                ActivationCostRoute::Printed,
            )),
            ..spell_goal(p, [0, 0, 3, 0, 0, 0], 0)
        };
        // The colored mana from Tournament Grounds cannot pay for the ability.
        let mut visited = HashSet::new();
        let world = FundingState::from_game(&g, &goal);
        assert!(!world.reachable(&goal, &mut visited));
        assert!(visited.is_empty(), "searched {} worlds", visited.len());

        let choose_cost = |mut game: Game, expected: &[u16]| {
            act(
                &mut game,
                Action::AnnounceActivate {
                    card: rider,
                    ability: 1,
                    counter_payment: Counters::default(),
                },
            );
            let mut menu = vec![Action::Concede];
            for &cost in expected {
                menu.push(Action::ChooseActivationCost { cost });
            }
            assert_eq!(game.legal_actions(), menu);
            let black = Action::ChooseActivationCost { cost: 0 };
            if expected.contains(&0) {
                iko::branch(&mut game, black);
            } else {
                reject(&mut game, black);
            }
        };
        choose_cost(g.clone(), &[1, 2, 3]);

        // An opposing Aura still grants its ability to the payer's land.
        for name in ["Grafted Growth", "Lithoform Blight"] {
            let mut enchanted = g.clone();
            let aura = put(&mut enchanted, p.other(), name, Zone::Battlefield);
            enchanted.state.objects[aura as usize].attached_to = Some(g.object_ref(land));
            choose_cost(enchanted, &[0, 1, 2, 3]);
        }

        // A controlled permanent can inherit the opponent's mana ability.
        spawn(&mut g, p, FOOD, Zone::Battlefield);
        let mut borrowed = g.clone();
        put(&mut borrowed, p, "Drana and Linvala", Zone::Battlefield);
        choose_cost(borrowed, &[0, 1, 2, 3]);

        // Changing control of the Goose also makes its Food payment relevant.
        g.record_control(g.object_ref(goose), p, None);
        g.state.objects[goose as usize].summoning_sick = false;
        choose_cost(g, &[0, 1, 2, 3]);
    }
}

#[test]
fn one_tapped_source_can_convert_twice_for_two_missing_symbols() {
    for p in [Player::P0, Player::P1] {
        let mut game = scenario(p);
        game.state.players[p.index()].mana = [0; 6];
        let card = put(&mut game, p, "Inspiring Veteran", Zone::Hand);
        let source = put(&mut game, p, "Signpost Scarecrow", Zone::Battlefield);
        game.state.objects[source as usize].tapped = true;
        let [a, b] = [(); 2].map(|_| put(&mut game, p, "Swamp", Zone::Battlefield));
        let mut discounted = game.clone();
        let c = put(&mut game, p, "Swamp", Zone::Battlefield);
        let start = Action::AnnounceCast { card };
        let spell = spell_goal(p, [1, 0, 0, 1, 0, 0], 0);
        let mut visited = HashSet::new();
        assert!(!spell_world(&game, card, &spell).reachable(&spell, &mut visited));
        assert!(visited.is_empty());
        reject(&mut game, start.clone());
        let d = put(&mut game, p, "Swamp", Zone::Battlefield);
        iko::branch(&mut game, start);
        let filter = |production| Action::AnnounceMana {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
            production,
        };
        let red = [0, 0, 0, 1, 0, 0];
        let white = [1, 0, 0, 0, 0, 0];
        let blue = [0, 1, 0, 0, 0, 0];

        // The floor on Training Grounds leaves a one-mana filter. Both
        // conversions are still legal, this time using just two lands.
        put(&mut discounted, p, "Training Grounds", Zone::Battlefield);
        iko::branch(&mut discounted, Action::AnnounceCast { card });
        for (land, production) in [(a, white), (b, red)] {
            act(&mut discounted, Action::TapMana { card: land });
            iko::branch(
                &mut discounted,
                Action::ActivateMana {
                    card: source,
                    ability: 0,
                    counter_payment: Counters::default(),
                    payment: [0, 0, 1, 0, 0, 0],
                    production,
                },
            );
        }
        pay(&mut discounted);
        settle(&mut discounted);
        assert!(discounted.on_battlefield(card));
        assert_eq!(discounted.state.players[p.index()].mana, [0; 6]);

        reject(&mut game, filter(blue));
        for (lands, output, color) in [([a, b], red, red), ([c, d], [0; 6], white)] {
            iko::branch(&mut game, filter(output));
            for land in lands {
                act(&mut game, Action::TapMana { card: land });
            }
            iko::branch(
                &mut game,
                Action::PayCosts {
                    payment: [0, 0, 2, 0, 0, 0],
                },
            );
            if output == [0; 6] {
                reject(&mut game, Action::ChooseMana { production: blue });
                iko::branch(&mut game, Action::ChooseMana { production: color });
            }
        }
        iko::branch(
            &mut game,
            Action::PayCosts {
                payment: spell.required,
            },
        );
        settle(&mut game);
        assert!(game.on_battlefield(card));
        assert!(game.object_view(source).tapped);
        assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    }
}

#[test]
fn first_artifact_discount_can_fund_a_spell_from_an_empty_mana_pool() {
    for p in [Player::P0, Player::P1] {
        let mut game = scenario(p);
        let walker = put(&mut game, p, "Tezzeret, Betrayer of Flesh", Zone::Hand);
        cast(&mut game, walker, None);
        settle(&mut game);
        let source = put(&mut game, p, "Signpost Scarecrow", Zone::Battlefield);
        let first = put(&mut game, p, "Gingerbrute", Zone::Hand);
        let second = put(&mut game, p, "Gingerbrute", Zone::Hand);
        game.state.players[p.index()].mana = [0; 6];
        let free = Action::ActivateMana {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
            payment: [0; 6],
            production: [0, 0, 0, 1, 0, 0],
        };
        assert!(game.legal_actions().contains(&free));
        let start = Action::AnnounceCast { card: first };
        assert!(
            game.legal_actions().contains(&start),
            "the first artifact activation produces one mana without an input"
        );
        iko::branch(&mut game, start);
        iko::branch(&mut game, free.clone());
        pay(&mut game);
        settle(&mut game);
        assert!(game.on_battlefield(first));
        assert_eq!(game.state.players[p.index()].mana, [0; 6]);
        assert!(game.on_battlefield(walker));
        reject(&mut game, free);
        reject(&mut game, Action::AnnounceCast { card: second });
    }
}

#[test]
fn a_discounted_filter_keeps_its_locked_cost_when_the_reducer_pays_for_it() {
    let p = Player::P0;
    let mut game = scenario(p);
    put(&mut game, p, "Vraska, the Silencer", Zone::Battlefield);
    let reducer = put(
        &mut game,
        p.other(),
        "Forensic Gadgeteer",
        Zone::Battlefield,
    );
    let kill = put(&mut game, p, "Murder", Zone::Hand);
    cast(&mut game, kill, Some(Target::Card(reducer)));
    for _ in 0..4 {
        act(&mut game, Action::Pass);
    }
    act(
        &mut game,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 1],
        },
    );
    settle(&mut game);
    assert!(game.has_subtype(reducer, "Treasure"));
    game.state.objects[reducer as usize].tapped = false;
    let card = put(&mut game, p, "Venerable Knight", Zone::Hand);
    game.state.players[p.index()].mana = [0; 6];
    let spell = spell_goal(p, [1, 0, 0, 0, 0, 0], 0);
    assert!(
        game.legal_actions()
            .iter()
            .any(|a| matches!(a, Action::TapGrantedMana { card, .. } if *card == reducer))
    );
    assert_eq!(
        spell_world(&game, card, &spell).total_mana_upper(),
        1,
        "the returned Treasure can provide one mana"
    );
    assert_eq!(
        spell_world(&game, card, &spell).possible_color_upper(),
        [1, 1, 1, 1, 1, 0],
        "the Treasure can supply any one color"
    );
    let source = put(&mut game, p, "Signpost Scarecrow", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card });
    let white = [1, 0, 0, 0, 0, 0];
    let blue = [0, 1, 0, 0, 0, 0];
    iko::branch(
        &mut game,
        Action::AnnounceMana {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
            production: white,
        },
    );
    let grantor = game.object_ref(reducer);
    iko::branch(
        &mut game,
        Action::TapGrantedMana {
            card: reducer,
            grantor,
            production: blue,
        },
    );
    if matches!(game.state.pending, Pending::EffectMana { .. }) {
        act(&mut game, Action::ChooseMana { production: blue });
    }
    assert_eq!(game.object_view(reducer).zone, Zone::Graveyard);
    let filter = game.funding_goal(game.state.announcing.as_ref().unwrap());
    assert_eq!(filter.generic, 1);
    assert!(
        !FundingState::from_game(&game, &filter).pending_filter_deficit(None),
        "the Treasure paid for a one-mana filter, not the printed two"
    );
    iko::branch(&mut game, Action::PayCosts { payment: blue });
    pay(&mut game);
    settle(&mut game);
    assert!(game.on_battlefield(card));
    assert_eq!(game.state.players[0].mana, [0; 6]);
}

#[test]
fn the_printed_filter_cost_cannot_replace_a_lower_announced_total() {
    let p = Player::P1;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Signpost Scarecrow", Zone::Battlefield);
    let provider = put(&mut game, p, "Training Grounds", Zone::Battlefield);
    let card = put(&mut game, p, "Venerable Knight", Zone::Hand);
    game.state.players[p.index()].mana = [0, 0, 0, 0, 0, 1];
    act(&mut game, Action::AnnounceCast { card });
    act(
        &mut game,
        Action::AnnounceMana {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
            production: [1, 0, 0, 0, 0, 0],
        },
    );
    game.move_object(provider, Zone::Graveyard);
    let goal = game.funding_goal(game.state.announcing.as_ref().unwrap());
    assert_eq!(goal.generic, 1);
    let world = FundingState::from_game(&game, &goal);
    assert!(
        !world.pending_filter_deficit(None),
        "the spell still has a one-for-one payment"
    );
}

fn free_filter(p: Player) -> (Game, CardId) {
    let mut game = scenario(p);
    game.state.players[p.index()].mana = [0; 6];
    put(
        &mut game,
        p,
        "Toph, the First Metalbender",
        Zone::Battlefield,
    );
    for _ in 0..2 {
        put(&mut game, p, "Blossoming Tortoise", Zone::Battlefield);
    }
    let source = put(&mut game, p, "Signpost Scarecrow", Zone::Battlefield);
    assert_ne!(game.object_view(source).kinds & 2, 0);
    (game, source)
}

#[test]
fn repeatable_free_production_proves_a_payment_without_one_search_node_per_mana() {
    for p in [Player::P0, Player::P1] {
        let (mut game, source) = free_filter(p);
        let card = put(&mut game, p, "Inspiring Veteran", Zone::Hand);
        let before = game.snapshot();
        let goal = spell_goal(p, [1, 0, 0, 1, 0, 0], 10);
        let mut visited = HashSet::new();
        assert!(spell_world(&game, card, &goal).reachable(&goal, &mut visited));
        assert!(
            visited.len() <= 2,
            "expanded {} nodes for a free mana source",
            visited.len()
        );
        assert_eq!(game.snapshot(), before);

        let mut xcast = game.clone();
        let hydra = put(&mut xcast, p, "Steelbane Hydra", Zone::Hand);
        let large = spell_goal(p, [0, 0, 0, 0, 2, 0], u32::MAX);
        let mut visited = HashSet::new();
        assert!(spell_world(&xcast, hydra, &large).reachable(&large, &mut visited));
        assert!(visited.len() <= 2);
        act(&mut xcast, Action::AnnounceCast { card: hydra });
        let domain = xcast.x_choice().unwrap();
        assert_eq!(domain.intervals.len(), 1);
        assert!(domain.contains(0) && domain.contains(u32::MAX));
        assert_eq!(xcast.state.players[p.index()].mana, [0; 6]);

        // Speculative funding must not manufacture floating mana in play.
        iko::branch(&mut game, Action::AnnounceCast { card });
        assert_eq!(game.state.players[p.index()].mana, [0; 6]);
        for production in [[0, 0, 0, 1, 0, 0], [1, 0, 0, 0, 0, 0]] {
            iko::branch(
                &mut game,
                Action::ActivateMana {
                    card: source,
                    ability: 0,
                    counter_payment: Counters::default(),
                    payment: [0; 6],
                    production,
                },
            );
        }
        assert_eq!(game.state.players[p.index()].mana, goal.required);
        pay(&mut game);
        settle(&mut game);
        assert!(game.on_battlefield(card));
        assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    }
}

#[test]
fn renewable_ordinary_mana_preserves_snow_and_colorless_requirements() {
    use rustmage_core::engine::funding::planner::Search;
    let p = Player::P0;
    let mut fixtures = Vec::new();
    for (land, payable) in [
        (None, false),
        (Some("Forest"), false),
        (Some("Thornwood Falls"), false),
        (Some("Castle Garenbrig"), false),
        (Some("The Great Henge"), false),
        (Some("Signpost Scarecrow"), false),
        (Some("Snow-Covered Forest"), true),
    ] {
        let (mut game, source) = free_filter(p);
        let augur = put(&mut game, p, "Frost Augur", Zone::Battlefield);
        if let Some(land) = land {
            put(&mut game, p, land, Zone::Battlefield);
        }
        let snow = FundingGoal {
            source: Some((
                game.object_ref(augur),
                0,
                Counters::default(),
                game.object_view(augur).card,
                None,
                ActivationCostRoute::Printed,
            )),
            ..spell_goal(p, [0; 6], 1)
        };
        assert_eq!(snow.snow_cost(), 1);
        let world = FundingState::from_game(&game, &snow);
        let initial = Search {
            world: &world,
            goal: &snow,
            evidence: None,
            visited: &mut HashSet::new(),
            completion: &mut |_| true,
        };
        let moves = initial.moves(false);
        assert!(moves.iter().any(|m| initial.free_filter(m)));
        assert_eq!(
            initial.renewable_shortfall(&moves),
            !payable,
            "initial {land:?}"
        );
        let first = world
            .moves(&snow)
            .into_iter()
            .find(|step| world.resources[step.resource].id == source)
            .unwrap();
        // Check the bound itself before ever attempting an unbounded search.
        assert!(world.visit_applied_for(&first, Some(&snow), &mut |next| {
            let search = Search {
                world: next,
                goal: &snow,
                evidence: None,
                visited: &mut HashSet::new(),
                completion: &mut |_| true,
            };
            let moves = search.moves(false);
            assert!(moves.iter().any(|m| search.renewable_color(m).is_some()));
            assert_eq!(
                search.renewable_shortfall(&moves),
                !payable,
                "land {land:?}"
            );
            true
        }));
        fixtures.push((land, payable, game, augur, snow));
    }

    for (land, payable, mut game, augur, snow) in fixtures {
        let world = FundingState::from_game(&game, &snow);
        let mut visited = HashSet::new();
        assert_eq!(world.reachable(&snow, &mut visited), payable);
        assert!(
            visited.len() <= 2,
            "{land:?} visited {} states",
            visited.len()
        );
        let clear = spell_goal(p, [0, 0, 0, 0, 0, 1], 0);
        let mut visited = HashSet::new();
        assert!(!FundingState::from_game(&game, &clear).reachable(&clear, &mut visited));
        assert!(
            visited.len() <= 2,
            "{land:?} visited {} states",
            visited.len()
        );
        let action = Action::AnnounceActivate {
            card: augur,
            ability: 0,
            counter_payment: Counters::default(),
        };
        if payable {
            act(&mut game, action);
        } else {
            reject(&mut game, action);
        }
    }
}

#[test]
fn basic_land_payment_queries_share_proofs_but_keep_each_action_in_order() {
    let p = Player::P0;
    let mut game = scenario(p);
    let bear = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let aura = put(&mut game, p, "Kenrith's Transformation", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(bear)));
    settle(&mut game);
    let [first, ..] = [(); 4].map(|_| put(&mut game, p, "Forest", Zone::Battlefield));
    for _ in 0..6 {
        put(&mut game, p, "Swamp", Zone::Battlefield);
    }
    let spell = put(&mut game, p, "Deathless Knight", Zone::Hand);
    for modified in [false, true] {
        let mut child = game.clone();
        if modified {
            let haven = put(&mut child, p, "Wolfwillow Haven", Zone::Hand);
            cast(&mut child, haven, Some(Target::Card(first)));
            settle(&mut child);
        }
        child.state.players[p.index()].mana = [0; 6];
        act(&mut child, Action::AnnounceCast { card: spell });
        act(&mut child, Action::ChooseSpellCost { cost: 4 });
        let goal = child.funding_goal(child.state.announcing.as_ref().unwrap());
        assert_eq!(goal.required, [0, 0, 4, 0, 0, 0]);
        let world = FundingState::from_game(&child, &goal);
        if !modified {
            let count = || ability_evaluation::EVALUATION_COUNT.with(std::cell::Cell::get);
            let before = count();
            assert_eq!(world.moves(&goal).len(), 10);
            let reads = count() - before;
            let before = count();
            assert!(!world.fixed_mana_cannot_pay(&goal));
            let bounds = count() - before;
            assert!(
                reads <= 1 && bounds <= 1,
                "listing ten taps used {reads} layer evaluations, checking the fixed payment used {bounds}"
            );
        }
        let mut ordinary = Vec::new();
        let mut checks = 0;
        world.visit_distinct_actions(
            &goal,
            |step| {
                world.visit_applied_for(step, Some(&goal), &mut |next| {
                    checks += 1;
                    next.reachable(&goal, &mut HashSet::new())
                })
            },
            &mut |a| {
                ordinary.push(a);
                false
            },
        );
        assert_eq!(checks, 10);
        let before = child.snapshot();
        let mut verified = Vec::new();
        let mut queries = 0;
        world.visit_spell_payment_moves(
            &goal,
            |next| {
                queries += 1;
                next.reachable(&goal, &mut HashSet::new())
            },
            &mut |a| {
                verified.push(a);
                false
            },
        );
        assert_eq!(queries, if modified { 3 } else { 2 });
        assert_eq!(verified, ordinary);
        let listed: Vec<_> = child
            .legal_actions()
            .into_iter()
            .filter(|a| matches!(a, Action::TapMana { .. }))
            .collect();
        assert_eq!(listed, ordinary);
        let mut first_only = 0;
        assert!(world.visit_spell_payment_moves(
            &goal,
            |next| {
                first_only += 1;
                next.reachable(&goal, &mut HashSet::new())
            },
            &mut |a| a == ordinary[0]
        ));
        assert_eq!(first_only, 1);
        assert_eq!(child.snapshot(), before);
        iko::branch(&mut child, ordinary[0].clone());
    }
}

#[test]
fn animated_forests_keep_distinct_colored_mana_grants_during_payment() {
    use rustmage_core::cards::{
        AnimationCreatureTypes, AnimationDuration, AnimationSpec, Keywords,
    };
    use rustmage_core::engine::characteristic_layers::AnimationTypeMode;
    let p = Player::P0;
    let mut game = scenario(p);
    let tyvar = put(&mut game, p, "Tyvar Kell", Zone::Battlefield);
    game.state.objects[tyvar as usize].counters.loyalty = 3;
    let [first, elf, ..] = [(); 6].map(|_| put(&mut game, p, "Forest", Zone::Battlefield));
    // Both animated lands are 3/3 green producers. Only the second has
    // all creature types, so Tyvar gives it the sole way to produce black.
    for (land, creature_types) in [
        (first, AnimationCreatureTypes::Named(&["Elemental"])),
        (elf, AnimationCreatureTypes::All),
    ] {
        game.change_object_form(
            game.object_ref(land),
            AnimationSpec {
                artifact: false,
                creature_types,
                base: Some((3, 3)),
                keywords: Keywords::NONE,
                duration: AnimationDuration::Permanent,
            },
            AnimationTypeMode::AddCreature,
        );
        assert_eq!(game.object_view(land).kinds & 3, 3);
    }
    assert!(!game.has_subtype(first, "Elf"));
    assert!(game.has_subtype(elf, "Elf"));
    game.state.players[p.index()].mana = [0; 6];
    let card = put(&mut game, p, "Cauldron Familiar", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card });
    let green = Action::TapMana { card: first };
    let wrong = Action::TapMana { card: elf };
    let black = Action::TapGrantedMana {
        card: elf,
        grantor: game.object_ref(tyvar),
        production: [0, 0, 1, 0, 0, 0],
    };
    let legal = game.legal_actions();
    assert!(legal.contains(&green));
    assert!(legal.contains(&black));
    assert!(
        !legal.contains(&wrong),
        "tapping the Elf for green strands the black spell"
    );
    reject(&mut game, wrong);
    iko::branch(&mut game, green);
    iko::branch(&mut game, black);
    pay(&mut game);
    settle(&mut game);
    assert!(game.on_battlefield(card));
    assert_eq!(game.state.players[p.index()].mana, [0, 0, 0, 0, 1, 0]);
}

fn check_renewable_progress(
    world: &FundingState<'_>,
    goal: &FundingGoal,
    source: CardId,
    context: &str,
) {
    use rustmage_core::engine::funding::planner::Search;
    let first = world
        .moves(goal)
        .into_iter()
        .find(|step| world.resources[step.resource].id == source)
        .unwrap();
    assert!(world.visit_applied_for(&first, Some(goal), &mut |next| {
        let search = Search {
            world: next,
            goal,
            evidence: None,
            visited: &mut HashSet::new(),
            completion: &mut |_| true,
        };
        let moves = search.moves(false);
        assert!(moves.iter().any(|m| search.renewable_color(m).is_some()));
        assert!(
            search.renewable_shortfall(&moves) || search.can_postpone_renewals(&moves),
            "{context} cannot be paid with more ordinary mana alone"
        );
        true
    }));
}

#[test]
fn a_free_filter_cannot_replace_a_forbidden_sacrifice() {
    let p = Player::P1;
    let (mut game, source) = free_filter(p);
    let charge = put(&mut game, p, "Knights' Charge", Zone::Battlefield);
    let prohibition = put(
        &mut game,
        p.other(),
        "Yasharn, Implacable Earth",
        Zone::Battlefield,
    );
    let goal = FundingGoal {
        source: Some((
            game.object_ref(charge),
            0,
            Counters::default(),
            game.object_view(charge).card,
            None,
            ActivationCostRoute::Printed,
        )),
        ..spell_goal(p, [1, 0, 1, 0, 0, 0], 6)
    };
    let world = FundingState::from_game(&game, &goal);
    check_renewable_progress(&world, &goal, source, "a prohibited sacrifice");
    put(&mut game, p, "Castle Garenbrig", Zone::Battlefield);
    let world = FundingState::from_game(&game, &goal);
    check_renewable_progress(
        &world,
        &goal,
        source,
        "a prohibited sacrifice with deferred mana",
    );
    put(&mut game, p, "The Great Henge", Zone::Battlefield);
    let world = FundingState::from_game(&game, &goal);
    check_renewable_progress(
        &world,
        &goal,
        source,
        "a life-gaining tap cannot remove a prohibition",
    );
    assert!(!world.reachable(&goal, &mut HashSet::new()));
    let activation = Action::AnnounceActivate {
        card: charge,
        ability: 0,
        counter_payment: Counters::default(),
    };
    reject(&mut game, activation.clone());
    game.move_object(prohibition, Zone::Graveyard);
    act(&mut game, activation);
}

#[test]
fn renewable_mana_can_wait_while_a_snow_or_treasure_source_is_considered() {
    use rustmage_core::cards::ManaCost;
    use rustmage_core::engine::mana_lots::Purpose;
    let p = Player::P0;
    for finite in ["Buried Treasure", "Llanowar Wastes", "Gilded Goose"] {
        let (mut game, source) = free_filter(p);
        let augur = put(&mut game, p, "Frost Augur", Zone::Battlefield);
        put(&mut game, p, finite, Zone::Battlefield);
        if finite == "Gilded Goose" {
            put(&mut game, p, "Gingerbrute", Zone::Battlefield);
        }
        let snow = FundingGoal {
            source: Some((
                game.object_ref(augur),
                0,
                Counters::default(),
                game.object_view(augur).card,
                None,
                ActivationCostRoute::Printed,
            )),
            ..spell_goal(p, [0; 6], 1)
        };
        let world = FundingState::from_game(&game, &snow);
        check_renewable_progress(&world, &snow, source, finite);
        let mut visited = HashSet::new();
        assert!(!world.reachable(&snow, &mut visited));
        assert!(
            visited.len() <= 36,
            "{finite} used {} states",
            visited.len()
        );
        reject(
            &mut game,
            Action::AnnounceActivate {
                card: augur,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
    }

    let (mut game, source) = free_filter(p);
    put(&mut game, p, "Buried Treasure", Zone::Battlefield);
    let rhox = put(&mut game, p, "Security Rhox", Zone::Hand);
    let goal = spell_goal(p, [0, 0, 0, 1, 1, 0], 0);
    let mut world = spell_world(&game, rhox, &goal);
    let Purpose::Spell(mut spell) = world.purpose else {
        panic!()
    };
    spell.treasure_mana_only = true;
    world.set_purpose(Purpose::Spell(spell));
    check_renewable_progress(&world, &goal, source, "a second Treasure");
    put(&mut game, p, "Castle Garenbrig", Zone::Battlefield);
    let mut world = spell_world(&game, rhox, &goal);
    world.set_purpose(Purpose::Spell(spell));
    check_renewable_progress(
        &world,
        &goal,
        source,
        "two Treasure units with deferred mana",
    );
    let route = Action::AnnounceCastWithTreasureAlternative {
        object: game.object_ref(rhox),
        face: CastFace::Normal,
        cost: ManaCost {
            generic: 0,
            colored: goal.required,
        },
        flash_surcharge: false,
        origin: PaidCastOrigin::Ordinary,
    };
    reject(&mut game, route.clone());
    put(&mut game, p, "Buried Treasure", Zone::Battlefield);
    act(&mut game, route);
}

#[test]
fn floating_inputs_cannot_buy_an_unaffordable_filter_during_payment() {
    let p = Player::P1;
    let mut game = captured_broom(p);
    let filter = put(&mut game, p, "Signpost Scarecrow", Zone::Battlefield);
    for _ in 0..2 {
        put(&mut game, p, "Mountain", Zone::Battlefield);
    }
    let spell = put(&mut game, p, "Irencrag Feat", Zone::Hand);
    game.state.players[p.index()].mana = [0, 0, 0, 2, 0, 0];
    act(&mut game, Action::AnnounceCast { card: spell });
    let goal = game.funding_goal(game.state.announcing.as_ref().unwrap());
    let world = FundingState::from_game(&game, &goal);
    let mut count = 0;
    let mut actions = Vec::new();
    world.visit_spell_payment_moves(
        &goal,
        |next| {
            count += 1;
            next.reachable(&goal, &mut HashSet::new())
        },
        &mut |a| {
            actions.push(a);
            false
        },
    );
    assert_eq!(actions.len(), 2);
    assert!(actions.iter().all(|a| matches!(a, Action::TapMana { .. })));
    assert!(
        count <= 2,
        "{count} proofs for two Mountains and five losing conversions"
    );
    reject(
        &mut game,
        Action::ActivateMana {
            card: filter,
            ability: 0,
            counter_payment: Counters::default(),
            payment: [0, 0, 0, 2, 0, 0],
            production: [0, 0, 0, 1, 0, 0],
        },
    );
}

#[test]
fn treasure_and_an_unpaid_tap_cannot_convert_ordinary_mana_into_snow() {
    let p = Player::P0;
    let (mut game, source) = free_filter(p);
    let augur = put(&mut game, p, "Frost Augur", Zone::Battlefield);
    put(&mut game, p, "Buried Treasure", Zone::Battlefield);
    put(&mut game, p, "Castle Garenbrig", Zone::Battlefield);
    let goal = FundingGoal {
        source: Some((
            game.object_ref(augur),
            0,
            Counters::default(),
            game.object_view(augur).card,
            None,
            ActivationCostRoute::Printed,
        )),
        ..spell_goal(p, [0; 6], 1)
    };
    let world = FundingState::from_game(&game, &goal);
    assert!(!world.deferred_moves(&goal).is_empty());
    check_renewable_progress(&world, &goal, source, "mixed inventory");
    let mut visited = HashSet::new();
    assert!(!world.reachable(&goal, &mut visited));
    assert!(visited.len() <= 6);
    let bear = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let aura = put(&mut game, p, "Kenrith's Transformation", Zone::Battlefield);
    game.state.objects[aura as usize].attached_to = Some(game.object_ref(bear));
    assert!(game.has_subtype(bear, "Elk"));
    let world = FundingState::from_game(&game, &goal);
    check_renewable_progress(&world, &goal, source, "a nonproducing Aura");
    assert!(!world.reachable(&goal, &mut HashSet::new()));
    put(&mut game, p.other(), "Tyvar Kell", Zone::Battlefield);
    let world = FundingState::from_game(&game, &goal);
    check_renewable_progress(&world, &goal, source, "an opposing static mana grant");
    assert!(!world.reachable(&goal, &mut HashSet::new()));
    put(&mut game, p, "Snow-Covered Forest", Zone::Battlefield);
    assert!(FundingState::from_game(&game, &goal).reachable(&goal, &mut HashSet::new()));
}

#[test]
fn a_snow_renewal_can_pay_after_ordinary_mana_covers_the_numeric_cost() {
    use rustmage_core::engine::funding::planner::Search;
    let p = Player::P1;
    let (mut game, ordinary) = free_filter(p);
    let snow = put(&mut game, p, "Signpost Scarecrow", Zone::Battlefield);
    let aura = put(&mut game, p, "Glittering Frost", Zone::Battlefield);
    game.state.objects[aura as usize].attached_to = Some(game.object_ref(snow));
    let spirit = put(&mut game, p, "Ascendant Spirit", Zone::Battlefield);
    let goal = FundingGoal {
        source: Some((
            game.object_ref(spirit),
            0,
            Counters::default(),
            game.object_view(spirit).card,
            None,
            ActivationCostRoute::Printed,
        )),
        ..spell_goal(p, [0; 6], 2)
    };
    assert_eq!(goal.snow_cost(), 2);
    let mut world = FundingState::from_game(&game, &goal);
    for source in [ordinary, snow] {
        let step = world
            .moves(&goal)
            .into_iter()
            .find(|m| world.resources[m.resource].id == source && m.ability == Some(0))
            .unwrap();
        let mut successor = None;
        assert!(world.visit_applied_for(&step, Some(&goal), &mut |next| {
            successor = Some(next.clone());
            true
        }));
        world = successor.unwrap();
    }
    let mut trial = Search {
        world: &world,
        goal: &goal,
        evidence: None,
        visited: &mut HashSet::new(),
        completion: &mut |_| true,
    };
    let moves = trial.moves(false);
    assert!(!trial.try_complete(&trial.payment()));
    assert!(
        trial.try_renewable_payment(&moves, [0; 6]),
        "renew with the snow producer even when the nominal cost is covered"
    );
    let mut visited = HashSet::new();
    assert!(world.reachable(&goal, &mut visited));
    assert!(visited.len() <= 2);
    iko::branch(
        &mut game,
        Action::AnnounceActivate {
            card: spirit,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    for card in [ordinary, snow, snow] {
        iko::branch(
            &mut game,
            Action::ActivateMana {
                card,
                ability: 0,
                counter_payment: Counters::default(),
                payment: [0; 6],
                production: [1, 0, 0, 0, 0, 0],
            },
        );
    }
    pay(&mut game);
    settle(&mut game);
    assert!(game.has_subtype(spirit, "Warrior"));
    assert_eq!(game.state.players[p.index()].mana, [1, 0, 0, 0, 0, 0]);
}

#[test]
fn a_public_target_tax_cannot_create_a_missing_sacrifice() {
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        g.state.players[p.index()].mana = [0; 6];
        let spell = put(&mut g, p, "Fling", Zone::Hand);
        let target = put(
            &mut g,
            p.other(),
            "Syr Elenora, the Discerning",
            Zone::Battlefield,
        );
        put(&mut g, p.other(), "The Magic Mirror", Zone::Battlefield);
        put(&mut g, p, "Sorcerous Spyglass", Zone::Battlefield);
        for i in 0..9 {
            put(
                &mut g,
                p,
                if i < 5 { "Mountain" } else { "Swamp" },
                Zone::Battlefield,
            );
        }
        let probe = |g: &Game| {
            let item = g.cast_preview(
                p,
                spell,
                Zone::Hand,
                g.object_ref(spell),
                g.state.next_stack_id,
                [0; 6],
            );
            let mut a = g.payment_announcement(item, Counters::default(), None, None);
            let price = a.cost_options().next();
            a.cost = price;
            a.cast_costs = Some(Box::default());
            a.initialize_cast_costs(false);
            let goal = g.funding_goal(&a);
            let mut world = FundingState::from_game(g, &goal);
            world.set_purpose(g.purpose_for_item(&a.item));
            world.set_payment_context(&a);
            world.additional_cost_deficit()
        };
        assert!(probe(&g), "no creature controlled by caster");
        reject(&mut g, Action::AnnounceCast { card: spell });
        let body = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        assert!(!probe(&g));
        iko::branch(&mut g, Action::AnnounceCast { card: spell });
        iko::aim(&mut g, Target::Card(target));
        let goal = g.funding_goal(g.state.announcing.as_ref().unwrap());
        assert_eq!((goal.generic, goal.required), (3, [0, 0, 0, 1, 0, 0]));
        assert!(g.on_battlefield(body));
    }
}

#[test]
fn fixed_control_and_equipment_preserve_activation_color_bounds() {
    use rustmage_core::cards::ChoiceColor;
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        g.state.players[p.index()].mana = [0; 6];
        let king = put(&mut g, p, "Kenrith, the Returned King", Zone::Battlefield);
        put(&mut g, p.other(), "Grizzly Bears", Zone::Graveyard);
        for name in [
            "Plains",
            "Plains",
            "Wind-Scarred Crag",
            "Wind-Scarred Crag",
            "Wind-Scarred Crag",
            "Island",
            "Forest",
            "Arcane Signet",
            "Arcane Signet",
            "Arcane Signet",
        ] {
            put(&mut g, p, name, Zone::Battlefield);
        }
        let banner = put(&mut g, p, "Heraldic Banner", Zone::Battlefield);
        g.set_entry_value(
            g.object_ref(banner),
            EntryChoiceValue::Color(ChoiceColor::White),
        );
        let goal = FundingGoal {
            source: Some((
                g.object_ref(king),
                4,
                Counters::default(),
                g.object_view(king).card,
                None,
                ActivationCostRoute::Printed,
            )),
            ..spell_goal(p, [0, 0, 1, 0, 0, 0], 4)
        };
        let check = |g: &Game, description: &str| {
            let world = FundingState::from_game(g, &goal);
            assert!(
                world.fixed_mana_cannot_pay(&goal),
                "no black with {description}"
            );
            let mut visited = HashSet::new();
            assert!(!world.reachable(&goal, &mut visited));
            assert!(visited.is_empty());
        };
        check(&g, "unassigned Signets");
        let mace = put(&mut g, p, "Mace of the Valiant", Zone::Battlefield);
        g.state.objects[mace as usize].attached_to = Some(g.object_ref(king));
        check(&g, "a scaling Equipment");
        let talisman = put(&mut g, p.other(), "Wishclaw Talisman", Zone::Battlefield);
        g.record_control(g.object_ref(talisman), p, None);
        assert_eq!(g.object_view(talisman).controller, p);
        check(&g, "transferred control of a Talisman");
        // An unrelated blocking restriction used to make Kenrith try
        // every order of the remaining taps for a missing color.
        put(&mut g, p, "Beloved Princess", Zone::Battlefield);
        check(&g, "a power restriction on blockers");
        put(&mut g, p, "Silverwing Squadron", Zone::Battlefield);
        check(&g, "a creature with characteristic-defining power");
        let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let aura = put(
            &mut g,
            p.other(),
            "Kenrith's Transformation",
            Zone::Battlefield,
        );
        g.state.objects[aura as usize].attached_to = Some(g.object_ref(bear));
        assert!(g.has_subtype(bear, "Elk"));
        check(&g, "a separate creature that lost its abilities");
        let action = Action::AnnounceActivate {
            card: king,
            ability: 4,
            counter_payment: Counters::default(),
        };
        reject(&mut g, action.clone());
        let land = put(&mut g, p.other(), "Swamp", Zone::Battlefield);
        g.record_control(g.object_ref(land), p, None);
        assert!(!FundingState::from_game(&g, &goal).fixed_mana_cannot_pay(&goal));
        iko::branch(&mut g, action);
    }
}

#[test]
fn a_passive_attachment_stat_does_not_invalidate_a_conversion_bound() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let aura = put(&mut g, p, "Kenrith's Transformation", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(bear)));
    settle(&mut g);
    for _ in 0..4 {
        put(&mut g, p, "Forest", Zone::Battlefield);
    }
    let signpost = put(&mut g, p, "Signpost Scarecrow", Zone::Battlefield);
    let spell = put(&mut g, p, "Signpost Scarecrow", Zone::Hand);
    let mace = put(&mut g, p.other(), "Mace of the Valiant", Zone::Battlefield);
    g.state.objects[mace as usize].attached_to = Some(g.object_ref(bear));
    g.state.players[p.index()].mana = [0; 6];
    let goal = spell_goal(p, [0; 6], 4);
    let world = spell_world(&g, spell, &goal);
    assert!(!world.fixed_mana_cannot_pay(&goal));
    assert!(world.filter_input_deficit(&goal, g.object_ref(signpost), 0, [1, 0, 0, 0, 0, 0]));
    act(&mut g, Action::AnnounceCast { card: spell });
    assert!(
        !g.legal_actions()
            .iter()
            .any(|a| matches!(a,Action::AnnounceMana{card,..} if *card==signpost))
    );
    put(&mut g, p, "Forest", Zone::Battlefield);
    assert!(
        g.legal_actions()
            .iter()
            .any(|a| matches!(a, Action::AnnounceMana {card,..} if *card == signpost))
    );
    let world = spell_world(&g, spell, &goal);
    assert!(!world.filter_input_deficit(&goal, g.object_ref(signpost), 0, [1, 0, 0, 0, 0, 0]));
}

#[test]
fn dynamic_power_preserves_threshold_production_bounds() {
    for source in ["Ilysian Caryatid", "Raucous Audience"] {
        let p = Player::P0;
        let mut g = scenario(p);
        g.state.players[0].mana = [0; 6];
        put(&mut g, p, source, Zone::Battlefield);
        let squadron = put(&mut g, p, "Silverwing Squadron", Zone::Battlefield);
        put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let two = put(&mut g, p, "Grizzly Bears", Zone::Hand);
        let four = put(&mut g, p, "Signpost Scarecrow", Zone::Hand);
        let large = spell_goal(p, [0; 6], 4);
        let small = spell_goal(p, [0, 0, 0, 0, 1, 0], 1);
        let check = |g: &Game| {
            // The actual amount changes, but one tap can never pay four.
            assert!(
                spell_world(g, four, &large).fixed_mana_cannot_pay(&large),
                "{source}"
            );
            assert!(!spell_world(g, two, &small).fixed_mana_cannot_pay(&small));
        };
        assert_eq!(g.stats(squadron).power, 3);
        check(&g);
        reject(&mut g, Action::AnnounceCast { card: two });
        put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        assert_eq!(g.stats(squadron).power, 4);
        check(&g);
        iko::branch(&mut g, Action::AnnounceCast { card: two });
    }
}

#[test]
fn food_costs_share_layer_queries_and_preserve_each_legal_goose() {
    let p = Player::P1;
    let mut game = scenario(p);
    for _ in 0..2 {
        let bear = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
        let aura = put(&mut game, p, "Kenrith's Transformation", Zone::Hand);
        cast(&mut game, aura, Some(Target::Card(bear)));
        settle(&mut game);
    }
    let geese = [(); 3].map(|_| put(&mut game, p, "Gilded Goose", Zone::Battlefield));
    for _ in 0..2 {
        put(&mut game, p, "Island", Zone::Battlefield);
    }
    for _ in 0..5 {
        let land = put(&mut game, p, "Forest", Zone::Battlefield);
        game.state.objects[land as usize].tapped = true;
    }
    let spell = put(&mut game, p, "Maraleaf Pixie", Zone::Hand);
    game.state.players[p.index()].mana = [0; 6];
    let goal = spell_goal(p, [0, 1, 0, 0, 1, 0], 0);
    let count = || ability_evaluation::EVALUATION_COUNT.with(std::cell::Cell::get);
    for owner in [p.other(), p] {
        spawn(&mut game, owner, FOOD, Zone::Battlefield);
        let world = spell_world(&game, spell, &goal);
        let start = count();
        let moves = world.moves(&goal);
        let reads = count() - start;
        // Two Islands and, with our Food, five outputs from each Goose.
        assert_eq!(moves.len(), if owner == p { 17 } else { 2 });
        assert!(
            reads <= 2,
            "listing payments took {reads} layer evaluations"
        );
        let start = count();
        let affordable = world.reachable(&goal, &mut HashSet::new());
        let checks = count() - start;
        assert_eq!(affordable, owner == p);
        assert!(
            checks <= 32,
            "checking viability took {checks} layer evaluations"
        );
    }
    let mut prohibited = game.clone();
    put(
        &mut prohibited,
        p.other(),
        "Yasharn, Implacable Earth",
        Zone::Battlefield,
    );
    reject(&mut prohibited, Action::AnnounceCast { card: spell });
    act(&mut game, Action::AnnounceCast { card: spell });
    let start = count();
    let offered: Vec<_> = game
        .legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::AnnounceMana {
                card,
                ability: 1,
                production,
                ..
            } => Some((card, production)),
            _ => None,
        })
        .collect();
    let reads = count() - start;
    // Each Goose can commit to green or defer its color until after paying.
    // Neither route can spend the opponent's Food.
    let expected = [[0, 0, 0, 0, 1, 0], [0; 6]]
        .into_iter()
        .flat_map(|production| geese.map(|card| (card, production)))
        .collect::<Vec<_>>();
    assert_eq!(offered, expected);
    assert!(
        reads <= 350,
        "the complete menu took {reads} layer evaluations"
    );
}

#[test]
fn animated_mana_filters_cannot_increase_dance_of_the_manses_x() {
    let p = Player::P1;
    let mut g = scenario(p);
    let eggs = [(); 2].map(|_| put(&mut g, p, "Golden Egg", Zone::Graveyard));
    let first = put(&mut g, p, "Dance of the Manse", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: first });
    act(&mut g, Action::ChooseX { value: 6 });
    for egg in eggs {
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(egg),
            },
        );
    }
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    pay(&mut g);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    // Two simultaneous entries and two draw triggers each require one order choice.
    choose(&mut g, |a| matches!(a, Action::ChooseEntryTimestamp { .. }));
    choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    settle(&mut g);
    for egg in eggs {
        assert_eq!(g.object_view(egg).kinds, 17);
        g.state.objects[egg as usize].summoning_sick = false;
    }
    for _ in 0..3 {
        put(&mut g, p, "Plains", Zone::Battlefield);
        put(&mut g, p, "Island", Zone::Battlefield);
    }
    let card = put(&mut g, p, "Dance of the Manse", Zone::Hand);
    g.state.players[p.index()].mana = [0; 6];
    let goal = spell_goal(p, [1, 1, 0, 0, 0, 0], 5);
    let world = spell_world(&g, card, &goal);
    let mut visited = HashSet::new();
    assert!(!world.reachable(&goal, &mut visited));
    assert!(
        visited.is_empty(),
        "the Eggs each cost a mana to make a mana"
    );
    assert_eq!(world.total_mana_upper(), 6);
    // If the caller has separately included a proposed activation's
    // input in its total, count gross tap outputs to avoid charging twice.
    assert_eq!(
        world
            .mana_upper_until(8, world.tap_mana_effects_upper(false), true)
            .0,
        8
    );
    act(&mut g, Action::AnnounceCast { card });
    reject(&mut g, Action::ChooseX { value: 5 });
    act(&mut g, Action::ChooseX { value: 4 });
}

#[test]
fn tap_filter_preserves_discounts_color_choices_and_late_payment() {
    let p = Player::P0;
    for discounted in [false, true] {
        let mut g = scenario(p);
        if discounted {
            let walker = put(&mut g, p, "Tezzeret, Betrayer of Flesh", Zone::Hand);
            cast(&mut g, walker, None);
            settle(&mut g);
        }
        let egg = put(&mut g, p, "Golden Egg", Zone::Battlefield);
        let land = put(&mut g, p, "Plains", Zone::Battlefield);
        let card = put(&mut g, p, "Dance of the Manse", Zone::Hand);
        g.state.players[p.index()].mana = [0; 6];
        let start = Action::AnnounceCast { card };
        let goal = spell_goal(p, [1, 1, 0, 0, 0, 0], 0);
        if !discounted {
            reject(&mut g, start.clone());
            put(&mut g, p, "Plains", Zone::Battlefield);
        }
        let world = spell_world(&g, card, &goal);
        assert!(world.reachable(&goal, &mut HashSet::new()));
        act(&mut g, start);
        act(&mut g, Action::ChooseX { value: 0 });
        if g.legal_actions().contains(&Action::FinishTargets) {
            act(&mut g, Action::FinishTargets);
        }
        let blue = [0, 1, 0, 0, 0, 0];
        if !discounted {
            // Announce before floating mana, pay the conversion, then
            // choose the missing color. The same land cannot pay twice.
            let mut late = g.clone();
            iko::branch(
                &mut late,
                Action::AnnounceMana {
                    card: egg,
                    ability: 0,
                    counter_payment: Counters::default(),
                    production: [0; 6],
                },
            );
            act(&mut late, Action::TapMana { card: land });
            pay(&mut late);
            reject(
                &mut late,
                Action::ChooseMana {
                    production: [1, 0, 0, 0, 0, 0],
                },
            );
            iko::branch(&mut late, Action::ChooseMana { production: blue });
            assert_eq!(late.object_view(egg).zone, Zone::Graveyard);
            choose(&mut late, |a| matches!(a, Action::TapMana { .. }));
            pay(&mut late);
            settle(&mut late);
            assert_eq!(late.object_view(card).zone, Zone::Graveyard);
            assert_eq!(late.state.players[p.index()].mana, [0; 6]);
            act(&mut g, Action::TapMana { card: land });
        }
        iko::branch(
            &mut g,
            Action::ActivateMana {
                card: egg,
                ability: 0,
                payment: [u32::from(!discounted), 0, 0, 0, 0, 0],
                counter_payment: Counters::default(),
                production: blue,
            },
        );
        assert_eq!(g.object_view(egg).zone, Zone::Graveyard);
        choose(&mut g, |a| matches!(a, Action::TapMana { .. }));
        act(
            &mut g,
            Action::PayCosts {
                payment: goal.required,
            },
        );
        settle(&mut g);
        assert_eq!(g.object_view(card).zone, Zone::Graveyard);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    }
}

#[test]
fn an_extra_mana_effect_can_turn_a_tap_filter_into_a_net_producer() {
    let p = Player::P0;
    for (benefactor, gain) in [("Kinnan, Bonder Prodigy", 1), ("Nyxbloom Ancient", 2)] {
        let mut g = scenario(p);
        put(&mut g, p, benefactor, Zone::Battlefield);
        let egg = put(&mut g, p, "Golden Egg", Zone::Battlefield);
        let card = put(&mut g, p, "Dance of the Manse", Zone::Hand);
        g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 1];
        let goal = spell_goal(p, [1, 1, 0, 0, 0, 0], gain);
        let world = spell_world(&g, card, &goal);
        assert!(
            world.total_mana_upper() >= goal.mana_total(),
            "{benefactor}"
        );
        assert!(world.reachable(&goal, &mut HashSet::new()), "{benefactor}");
        act(&mut g, Action::AnnounceCast { card });
        act(&mut g, Action::ChooseX { value: gain });
        if g.legal_actions().contains(&Action::FinishTargets) {
            act(&mut g, Action::FinishTargets);
        }
        iko::branch(
            &mut g,
            Action::ActivateMana {
                card: egg,
                ability: 0,
                payment: [0, 0, 0, 0, 0, 1],
                counter_payment: Counters::default(),
                production: [0, 1, 0, 0, 0, 0],
            },
        );
        assert_eq!(g.state.players[p.index()].mana, [1, 1 + gain, 0, 0, 0, 0]);
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    }
}
