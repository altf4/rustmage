//! Regression traces from issue #684 and exact fixed-world pruning witnesses.
mod support;

use rustmage as _;
use rustmage_core::cards::{Counters, EntryChoiceValue};
use rustmage_core::engine::funding::{FundingGoal, FundingState};
use rustmage_core::engine::*;
use rustmage_core::protocol::{Request, Session};
use std::collections::HashSet;
use support::*;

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
