//! Regression traces from issue #684 and exact fixed-world pruning witnesses.
#[path = "support/iko.rs"]
mod iko;
mod support;

use rustmage as _;
use rustmage_core::cards::{Card, CounterKind, Counters, EntryChoiceValue};
use rustmage_core::engine::funding::{FundingGoal, FundingState};
use rustmage_core::engine::*;
use rustmage_core::protocol::{Request, Session};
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
fn opposing_ironheart_does_not_offer_improvise_for_craft() {
    let p = Player::P0;
    let (game, jewel) = craft_position(p, 5);
    let payments = |mut game: Game| {
        act(&mut game, announce(jewel));
        act(&mut game, Action::BeginOrderedCosts);
        choose_clause(&mut game, CastCostClause::Mana);
        let actions = game.legal_actions();
        assert_eq!(game.state.pending, Pending::PayCosts { player: p });
        assert!(actions.iter().any(|a| matches!(a, Action::PayCosts { .. })));
        actions
    };
    let control = payments(game.clone());
    let mut opposed = game;
    put(
        &mut opposed,
        p.other(),
        "Ironheart, Clever Champion",
        Zone::Battlefield,
    );
    assert_eq!(payments(opposed), control);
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
        rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.set(0);
        assert!(world.fixed_mana_cannot_pay(&goal));
        assert!(!world.reachable(&goal));
        assert!(
            rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.get() == 0,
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
    use rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS;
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
        game.visit_activations(jewel, p, true, None, &mut |action| {
            action == announce(jewel)
        })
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
                TEST_PAYMENT_PROJECTIONS.set(0);
                GROUPS.set(0);
                let start = std::time::Instant::now();
                assert!(!offered(&game));
                let states = TEST_PAYMENT_PROJECTIONS.get();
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
    // The Goldhound is simple, but the preview must not simulate a
    // linked return and then depend on that new mana source.
    let saved = g.snapshot();
    assert!(
        !g.visit_activations(jewel, p, true, None, &mut |action| action
            == announce(jewel))
    );
    assert_eq!(g.snapshot(), saved);
    iko::branch(
        &mut g,
        Action::ActivateMana {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
            payment: [0; 6],
            production: [0, 1, 0, 0, 0, 0],
        },
    );
    assert!(g.on_battlefield(captive));
    assert!(
        g.visit_activations(jewel, p, true, None, &mut |action| action
            == announce(jewel))
    );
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
            rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.set(0);
            assert!(!world.reachable(&goal));
            assert!(rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.get() == 0);
        }
    }
}

// MAT mirrored start, seed 2023063871, after Campus Renovation resolves.
// Niv-Mizzet grants jump-start. All the mana is present, but the hand is empty.
#[test]
fn jump_start_requires_a_discard_even_with_more_than_enough_mana() {
    use rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS;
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
    TEST_PAYMENT_PROJECTIONS.set(0);
    assert!(!offered(&g));
    let expanded = TEST_PAYMENT_PROJECTIONS.get();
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
        rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.set(0);
        assert_eq!(world.reachable(&goal), !tapped);
        if tapped {
            assert!(
                rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.get() == 0,
                "searched {} worlds without black mana",
                rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.get()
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
                rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.set(0);
                assert_eq!(world.reachable(&goal), generic == 5);
                if generic > 5 {
                    assert!(
                        rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.get()
                            == 0,
                        "link={link} passage={passage} X={generic} searched {}",
                        rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.get()
                    );
                }
            }
        }
    }
}

#[test]
fn hartford_craft_needs_a_second_artifact_before_tapping_lands() {
    use rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS;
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
            None,
            &mut |a| matches!(a, Action::AnnounceActivate { card, .. } if card == saw),
        )
    };
    let before = g.snapshot();
    TEST_PAYMENT_PROJECTIONS.set(0);
    let start = std::time::Instant::now();
    assert!(!offers_craft(&g));
    let count = TEST_PAYMENT_PROJECTIONS.get();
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
    let mut visible = 0;
    let mut recomputed = 0;
    for row in rows.take(725) {
        let viewer = match serde_json::from_value(row["request"].clone()).unwrap() {
            Request::Step {
                actor,
                revision,
                index,
                viewer,
            } => {
                game.apply_index(actor, revision, index).unwrap();
                viewer
            }
            Request::Act {
                actor,
                action,
                viewer,
                ..
            } => {
                game.apply(actor, action).unwrap();
                viewer
            }
            Request::Observe { viewer } => viewer,
            _ => panic!("unexpected request"),
        };
        Game::take_observed_characteristic_work();
        let view = game.observe(viewer);
        visible += view.objects.len();
        recomputed += Game::take_observed_characteristic_work();
        // No merged or phased objects in this trace. A direct view is the
        // uncached reference, including the non-serialized witnesses.
        for object in &view.objects {
            assert_eq!(object, &game.object_view(object.id));
        }
    }
    eprintln!("Recomputed characteristics for {recomputed} of {visible} visible rows");
    assert!(recomputed < visible);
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
    rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.set(0);
    assert!(!world.reachable(&goal));
    assert!(rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.get() == 0);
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
fn filters_and_evidence_are_manual_even_when_the_input_is_available() {
    let payer = Player::P0;
    let mut game = scenario(payer);
    game.state.players[payer.index()].mana = [0; 6];
    for _ in 0..4 {
        put(&mut game, payer, "Giant's Boulder", Zone::Battlefield);
    }
    assert!(resolution_mana_candidates(&game, payer).is_empty());

    let mut taxed = game.clone();
    tax_activations(&mut taxed, payer, "Giant's Boulder");
    taxed.state.players[payer.index()].mana[5] = 2;
    assert!(resolution_mana_candidates(&taxed, payer).is_empty());

    let cryptex = put(&mut game, payer, "Cryptex", Zone::Battlefield);
    let announce = Action::AnnounceMana {
        card: cryptex,
        ability: 0,
        counter_payment: Counters::default(),
        production: [0; 6],
    };
    reject(&mut game, announce.clone());
    assert!(resolution_mana_candidates(&game, payer).is_empty());
    put(&mut game, payer, "Serra Angel", Zone::Graveyard);
    assert!(resolution_mana_candidates(&game, payer).is_empty());
    iko::branch(&mut game, announce);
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
        rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.set(0);
        assert!(!spell_world(&game, card, &goal).reachable(&goal));
        assert!(
            rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.get() == 0,
            "five taps cannot cover X=4 plus GG"
        );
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
        iko::branch(&mut game, action.clone());
        for _ in 0..2 {
            choose(&mut game, |a| matches!(a, Action::TapMana { .. }));
        }
        pay(&mut game);
        iko::branch(&mut game, Action::AnnounceCast { card });
        reject(&mut game, action);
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
        rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.set(0);
        assert!(!spell_world(&game, card, &green).reachable(&green));
        assert!(
            rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.get() == 0,
            "only three green sources"
        );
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
        rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.set(0);
        let world = FundingState::from_game(&g, &goal);
        assert!(!world.reachable(&goal));
        assert!(
            rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.get() == 0,
            "searched {} worlds",
            rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.get()
        );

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
        // The granted tap with a life cost counts unless the payer is short.
        for name in ["Grafted Growth", "Lithoform Blight"] {
            let mut enchanted = g.clone();
            let aura = put(&mut enchanted, p.other(), name, Zone::Battlefield);
            enchanted.state.objects[aura as usize].attached_to = Some(g.object_ref(land));
            if name == "Lithoform Blight" {
                let mut short = enchanted.clone();
                short.state.players[p.index()].life = 0;
                choose_cost(short, &[1, 2, 3]);
                choose_cost(enchanted.clone(), &[0, 1, 2, 3]);
                let action = Action::AnnounceGrantedManaTemplate {
                    source: enchanted.object_ref(land),
                    grantor: enchanted.object_ref(aura),
                    ability: 1,
                    production: [0, 0, 1, 0, 0, 0],
                };
                iko::branch(&mut enchanted, action);
                pay(&mut enchanted);
                assert_eq!(enchanted.state.players[p.index()].life, 19);
            }
            choose_cost(enchanted, &[0, 1, 2, 3]);
        }

        // Borrowing the ability or gaining control of the Goose still
        // requires a manual Food payment before announcing the Rider.
        spawn(&mut g, p, FOOD, Zone::Battlefield);
        let mut borrowed = g.clone();
        put(&mut borrowed, p, "Drana and Linvala", Zone::Battlefield);
        choose_cost(borrowed, &[1, 2, 3]);

        g.record_control(g.object_ref(goose), p, None);
        g.state.objects[goose as usize].summoning_sick = false;
        choose_cost(g.clone(), &[1, 2, 3]);
        act(
            &mut g,
            Action::AnnounceMana {
                card: goose,
                ability: 1,
                counter_payment: Counters::default(),
                production: [0, 0, 1, 0, 0, 0],
            },
        );
        choose(&mut g, |a| matches!(a, Action::ChooseAdditionalCost { .. }));
        pay(&mut g);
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
        rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.set(0);
        assert!(!spell_world(&game, card, &spell).reachable(&spell));
        assert!(rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.get() == 0);
        reject(&mut game, start.clone());
        let d = put(&mut game, p, "Swamp", Zone::Battlefield);
        reject(&mut game, start.clone());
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
        reject(&mut discounted, start.clone());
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
        iko::branch(&mut discounted, start.clone());
        pay(&mut discounted);
        settle(&mut discounted);
        assert!(discounted.on_battlefield(card));
        assert_eq!(discounted.state.players[p.index()].mana, [0; 6]);

        assert!(game.legal_actions().contains(&filter(blue)));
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
                let mut wrong = game.clone();
                iko::branch(&mut wrong, Action::ChooseMana { production: blue });
                reject(&mut wrong, start.clone());
                iko::branch(&mut game, Action::ChooseMana { production: color });
            }
        }
        iko::branch(&mut game, start);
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
        reject(&mut game, start.clone());
        iko::branch(&mut game, free.clone());
        iko::branch(&mut game, start);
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
fn departing_treasure_multipliers_do_not_amplify_each_other_twice() {
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Vraska, the Silencer", Zone::Battlefield);
    let treasures = [0, 1].map(|_| {
        let card = put(&mut g, p.other(), "Nyxbloom Ancient", Zone::Battlefield);
        let kill = put(&mut g, p, "Murder", Zone::Hand);
        cast(&mut g, kill, Some(Target::Card(card)));
        for _ in 0..4 {
            act(&mut g, Action::Pass);
        }
        act(
            &mut g,
            Action::PayResolutionMana {
                payment: [0, 0, 0, 0, 0, 1],
            },
        );
        settle(&mut g);
        assert!(g.has_subtype(card, "Treasure"));
        g.state.objects[card as usize].tapped = false;
        g.object_ref(card)
    });
    let four = put(&mut g, p, "Hill Giant", Zone::Hand);
    let five = put(&mut g, p, "Serra Angel", Zone::Hand);
    g.state.players[p.index()].mana = [0; 6];
    let too_much = Action::AnnounceCast { card: five };
    let menu = g.legal_actions();
    for (first, last) in [(treasures[0], treasures[1]), (treasures[1], treasures[0])] {
        let mut path = g.clone();
        let tap = |grantor: ObjectRef| Action::TapGrantedMana {
            card: grantor.card,
            grantor,
            production: [0, 0, 0, 1, 0, 0],
        };
        iko::branch(&mut path, tap(first));
        assert_eq!(path.state.players[0].mana, [0, 0, 0, 3, 0, 0]);
        assert!(
            path.legal_actions()
                .contains(&Action::AnnounceCast { card: four })
        );
        iko::branch(&mut path, tap(last));
        assert_eq!(path.state.players[0].mana, [0, 0, 0, 4, 0, 0]);
        reject(&mut path, too_much.clone());
        cast(&mut path, four, None);
        settle(&mut path);
        assert!(path.on_battlefield(four));
    }
    assert!(!menu.contains(&too_much), "only four mana in either order");
    reject(&mut g, too_much);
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
        FundingState::from_game(&game, &filter).reachable(&filter),
        "the Treasure paid for a one-mana filter, not the printed two"
    );
    iko::branch(&mut game, Action::PayCosts { payment: blue });
    iko::branch(&mut game, Action::AnnounceCast { card });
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
    reject(&mut game, Action::AnnounceCast { card });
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
    assert!(world.reachable(&goal), "the filter still costs one mana");
    pay(&mut game);
    iko::branch(&mut game, Action::AnnounceCast { card });
    pay(&mut game);
    settle(&mut game);
    assert!(game.on_battlefield(card));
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
fn repeatable_free_filters_require_real_activations_even_for_maximum_x() {
    for p in [Player::P0, Player::P1] {
        let (mut game, source) = free_filter(p);
        let card = put(&mut game, p, "Inspiring Veteran", Zone::Hand);
        let before = game.snapshot();
        let goal = spell_goal(p, [1, 0, 0, 1, 0, 0], 10);
        rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.set(0);
        assert!(!spell_world(&game, card, &goal).reachable(&goal));
        assert_eq!(
            rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.get(),
            0
        );
        assert_eq!(game.snapshot(), before);

        let mut xcast = game.clone();
        let hydra = put(&mut xcast, p, "Steelbane Hydra", Zone::Hand);
        let large = spell_goal(p, [0, 0, 0, 0, 2, 0], u32::MAX);
        rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.set(0);
        assert!(!spell_world(&xcast, hydra, &large).reachable(&large));
        assert_eq!(
            rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.get(),
            0
        );
        reject(&mut xcast, Action::AnnounceCast { card: hydra });
        assert_eq!(xcast.state.players[p.index()].mana, [0; 6]);

        // Speculative funding must not manufacture floating mana in play.
        reject(&mut game, Action::AnnounceCast { card });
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
        iko::branch(&mut game, Action::AnnounceCast { card });
        pay(&mut game);
        settle(&mut game);
        assert!(game.on_battlefield(card));
        assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    }
}

#[test]
fn renewable_ordinary_mana_preserves_snow_and_colorless_requirements() {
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
        check_manual_filter(&world, &snow, source, "snow requirement");
        assert_eq!(world.reachable(&snow), payable, "{land:?}");
        fixtures.push((land, payable, game, augur, snow));
    }

    for (land, payable, mut game, augur, snow) in fixtures {
        let world = FundingState::from_game(&game, &snow);
        rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.set(0);
        assert_eq!(world.reachable(&snow), payable);
        assert!(
            rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.get() <= 2,
            "{land:?} visited {} states",
            rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.get()
        );
        let clear = spell_goal(p, [0, 0, 0, 0, 0, 1], 0);
        rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.set(0);
        assert!(!FundingState::from_game(&game, &clear).reachable(&clear));
        assert!(
            rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.get() <= 2,
            "{land:?} visited {} states",
            rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.get()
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
fn guarded_producers_beyond_the_payment_window_remain_manual_at_priority() {
    let p = Player::P0;
    let mut game = scenario(p);
    game.state.players[p.index()].mana = [0; 6];
    let mut last = 0;
    for _ in 0..65 {
        last = put(&mut game, p, "Wastewood Verge", Zone::Battlefield);
    }
    let goal = spell_goal(p, [0; 6], 65);
    let world = FundingState::from_game(&game, &goal);
    assert!(!world.reachable(&goal));
    ability_evaluation::SUBTYPE_SCANS.set(0);
    let manual = game
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::ActivateMana { card, ability: 0, .. } if *card == last))
        .unwrap();
    assert_eq!(ability_evaluation::SUBTYPE_SCANS.get(), 1);
    assert!(!world.visit_spell_payment_moves(&goal, Some(&manual), |_| true, &mut |_| true));
    assert!(!world.visit_spell_payment_moves(&goal, None, |_| true, &mut |a| a == manual));
    act(&mut game, manual);
    assert!(game.state.objects[last as usize].tapped);
    let world = FundingState::from_game(&game, &goal);
    assert!(world.reachable(&goal));
    // A different position can expose the conditional black output.
    put(&mut game, p, "Forest", Zone::Battlefield);
    ability_evaluation::SUBTYPE_SCANS.set(0);
    let alternatives = game
        .legal_actions()
        .into_iter()
        .filter(|a| matches!(a, Action::ActivateMana { ability: 1, .. }))
        .count();
    assert_eq!(alternatives, 64);
    assert_eq!(ability_evaluation::SUBTYPE_SCANS.get(), 1);
}

#[test]
fn repeated_payment_modes_share_success_and_failure_without_losing_source_identity() {
    let p = Player::P0;
    for name in ["Starting Town", "Buried Treasure", "Overgrown Tomb"] {
        for count in [16, 128, 256] {
            let mut game = scenario(p);
            game.state.players[p.index()].mana = [0; 6];
            let ids = (0..count)
                .map(|_| put(&mut game, p, name, Zone::Battlefield))
                .collect::<Vec<_>>();
            let before = game.snapshot();
            for (cost, payable) in [(3, true), (count + 1, false)] {
                let goal = spell_goal(p, [0; 6], cost);
                let world = FundingState::from_game(&game, &goal);
                use rustmage_core::engine::funding::TEST_SOURCE_PROBES;
                TEST_SOURCE_PROBES.set(0);
                let mut queries = 0;
                let mut shown = Vec::new();
                world.visit_spell_payment_moves(
                    &goal,
                    None,
                    |next| {
                        queries += 1;
                        next.reachable(&goal)
                    },
                    &mut |a| {
                        shown.push(a);
                        false
                    },
                );
                // Five colors, possibly colorless, and a late color choice
                // which can itself have five results. Zero modes are not free.
                eprintln!(
                    "{name} x{count}, cost {cost}, {queries} checks, {} actions",
                    shown.len()
                );
                assert!(
                    queries <= 12,
                    "{name} x{count}, cost {cost}: {queries} checks"
                );
                let probes = TEST_SOURCE_PROBES.get();
                assert!(
                    probes <= 1 + queries,
                    "{name} x{count}, cost {cost}: {probes} provider checks"
                );
                if payable {
                    let moves = world.action_moves(&goal);
                    assert_eq!(
                        shown,
                        moves.iter().map(|m| world.action(m)).collect::<Vec<_>>()
                    );
                    let last = if name == "Overgrown Tomb" {
                        assert_eq!(shown.len(), ids.len() * 2);
                        shown
                            .iter()
                            .find(|a| {
                                matches!(a, Action::TapGrantedMana { card, grantor, .. }
                            if Some(card) == ids.last() && *grantor == game.object_ref(*card))
                            })
                            .unwrap()
                    } else {
                        assert!(shown.len() >= ids.len() * 5);
                        let last = shown.last().unwrap();
                        assert!(
                            matches!(last, Action::ActivateMana { card, .. } if Some(card) == ids.last())
                        );
                        last
                    };
                    let mut checks = 0;
                    assert!(world.visit_spell_payment_moves(
                        &goal,
                        Some(last),
                        |next| {
                            checks += 1;
                            next.reachable(&goal)
                        },
                        &mut |a| a == *last
                    ));
                    assert_eq!(checks, 1);
                } else {
                    assert!(shown.is_empty());
                }
            }
            assert_eq!(game.snapshot(), before);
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
    for (modified, passage) in [(false, false), (true, false), (false, true), (true, true)] {
        let mut child = game.clone();
        if modified {
            let haven = put(&mut child, p, "Wolfwillow Haven", Zone::Hand);
            cast(&mut child, haven, Some(Target::Card(first)));
            settle(&mut child);
        }
        if passage {
            use rustmage_core::cards::BasicLandType;
            let id = put(
                &mut child,
                Player::P1,
                "Multiversal Passage",
                Zone::Battlefield,
            );
            child.set_entry_value(
                child.object_ref(id),
                EntryChoiceValue::BasicLandType(BasicLandType::Island),
            );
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
        // Price each concrete land independently as a reference for the
        // grouped listing. The production path must not repeat this work.
        for step in world.action_moves(&goal) {
            if world.visit_applied(&step, &mut |next| {
                checks += 1;
                next.reachable(&goal)
            }) {
                ordinary.push(world.action(&step));
            }
        }
        assert_eq!(checks, 10);
        let before = child.snapshot();
        let mut verified = Vec::new();
        let mut queries = 0;
        world.visit_spell_payment_moves(
            &goal,
            None,
            |next| {
                queries += 1;
                next.reachable(&goal)
            },
            &mut |a| {
                verified.push(a);
                false
            },
        );
        let before_menu = ability_evaluation::EVALUATION_COUNT.get();
        assert_eq!(verified, ordinary);
        let listed: Vec<_> = child
            .legal_actions()
            .into_iter()
            .filter(|a| matches!(a, Action::TapMana { .. }))
            .collect();
        assert_eq!(listed, ordinary);
        let reads = ability_evaluation::EVALUATION_COUNT.get() - before_menu;
        assert_eq!(queries, if modified { 3 } else { 2 });
        // One parent, one continuation per distinct producer, and only
        // the enchanted Forest needs a post-tap trigger query.
        assert!(
            reads <= 1 + queries + usize::from(modified),
            "passage={passage} modified={modified} used {reads} full evaluations"
        );
        let mut first_only = 0;
        assert!(world.visit_spell_payment_moves(
            &goal,
            None,
            |next| {
                first_only += 1;
                next.reachable(&goal)
            },
            &mut |a| a == ordinary[0]
        ));
        assert_eq!(first_only, 1);
        assert_eq!(child.snapshot(), before);
        iko::branch(&mut child, ordinary[0].clone());
    }
}

#[test]
fn chosen_land_type_keeps_the_existing_payment_window() {
    use rustmage_core::cards::BasicLandType;
    let p = Player::P0;
    let mut game = scenario(p);
    let id = put(
        &mut game,
        Player::P1,
        "Multiversal Passage",
        Zone::Battlefield,
    );
    game.set_entry_value(
        game.object_ref(id),
        EntryChoiceValue::BasicLandType(BasicLandType::Island),
    );
    let lands = [(); 65].map(|_| put(&mut game, p, "Island", Zone::Battlefield));
    let goal = spell_goal(p, [0; 6], 1);
    let world = FundingState::from_game(&game, &goal);
    let mut actions = Vec::new();
    world.visit_spell_payment_moves(&goal, None, |_| true, &mut |a| {
        actions.push(a);
        false
    });
    assert_eq!(
        actions,
        lands[..64]
            .iter()
            .map(|&card| Action::TapMana { card })
            .collect::<Vec<_>>()
    );
    let beyond = Action::TapMana { card: lands[64] };
    assert!(!world.visit_spell_payment_moves(&goal, Some(&beyond), |_| true, &mut |_| true));
    assert!(game.legal_actions().contains(&beyond));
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

fn check_manual_filter(
    world: &FundingState<'_>,
    goal: &FundingGoal,
    source: CardId,
    context: &str,
) {
    assert!(
        world
            .moves(goal)
            .iter()
            .all(|step| world.resources[step.resource].id != source),
        "{context} must not use a filter before the player supplies its mana"
    );
}

// Castle's second ability can open a nested mana payment. It cannot
// supply missing life or counters, even with free input mana.
fn mana_inventories(mut game: Game, player: Player) -> [Game; 2] {
    let original = game.clone();
    put(&mut game, player, "Castle Garenbrig", Zone::Battlefield);
    [game, original]
}

// Check both the absence of a speculative mana activation and whether
// the remaining costs can actually be paid after floating enough mana.
#[track_caller]
fn check_manual_life_payment(
    world: &FundingState<'_>,
    goal: &FundingGoal,
    filter: CardId,
    henge: CardId,
    payable: bool,
) {
    check_manual_filter(world, goal, filter, "discounted Scarecrow");
    check_manual_filter(world, goal, henge, "life gain");
    let mut funded = world.clone();
    funded.mana = [8; 6];
    assert_eq!(
        world.game.check_work(|| funded.reachable(goal)),
        Some(payable),
        "life = {}, source = {:?}",
        world.life,
        goal.source
    );
}

#[test]
fn a_free_filter_cannot_replace_phyrexian_life_for_plot() {
    use rustmage_core::cards::ManaCost;

    let p = Player::P0;
    let (mut game, source) = free_filter(p);
    put(&mut game, p, "Fblthp, Lost on the Range", Zone::Battlefield);
    let henge = put(&mut game, p, "The Great Henge", Zone::Battlefield);
    let jace = put(&mut game, p, "Jace, the Perfected Mind", Zone::Library);
    game.begin_library_top_plot(
        p,
        game.object_ref(jace),
        ManaCost {
            colored: [0, 1, 0, 0, 0, 0],
            generic: 2,
        },
        std::num::NonZeroU16::new(2),
        None,
    );
    let request = *game.plot_payment().unwrap();
    let goal = request.goal();
    for mut game in mana_inventories(game, p) {
        for (life, tapped) in [(1, true), (1, false), (2, true)] {
            game.state.players[p.index()].life = life;
            game.state.objects[henge as usize].tapped = tapped;
            let world = FundingState::from_game(&game, &goal);
            check_manual_life_payment(&world, &goal, source, henge, life >= 2);
        }
    }
}

#[test]
fn a_free_filter_cannot_replace_phyrexian_life_for_embalm() {
    let p = Player::P0;
    let (mut game, source) = free_filter(p);
    let henge = put(&mut game, p, "The Great Henge", Zone::Battlefield);
    let card = put(&mut game, p, "Omnath, Locus of All", Zone::Graveyard);
    let goal = FundingGoal {
        source: Some((
            game.object_ref(card),
            embalm::ACTIVATION_INDEX,
            Counters::default(),
            game.object_view(card).card,
            None,
            ActivationCostRoute::PhyrexianLife,
        )),
        ..spell_goal(p, [1, 1, 0, 1, 1, 0], 0)
    };
    for mut game in mana_inventories(game, p) {
        for (life, tapped) in [(1, true), (1, false), (2, true)] {
            game.state.players[p.index()].life = life;
            game.state.objects[henge as usize].tapped = tapped;
            let world = FundingState::from_game(&game, &goal);
            check_manual_life_payment(&world, &goal, source, henge, life >= 2);
        }
        put(&mut game, p.other(), "Karn's Sylex", Zone::Battlefield);
        game.state.players[p.index()].life = 20;
        let world = FundingState::from_game(&game, &goal);
        check_manual_life_payment(&world, &goal, source, henge, false);
    }
}

#[test]
fn a_free_filter_cannot_repeat_a_life_gain_tap() {
    let p = Player::P0;
    let (mut game, source) = free_filter(p);
    put(&mut game, p, "Castle Garenbrig", Zone::Battlefield);
    let henge = put(&mut game, p, "The Great Henge", Zone::Battlefield);
    put(&mut game, p, "Noctis, Prince of Lucis", Zone::Battlefield);
    put(&mut game, p, "Encroaching Mycosynth", Zone::Battlefield);
    let card = put(&mut game, p, "Tenacious Underdog", Zone::Graveyard);
    let mut item = game.cast_preview(
        p,
        card,
        Zone::Graveyard,
        game.object_ref(card),
        game.state.next_stack_id,
        [0; 6],
    );
    item.cast.as_mut().unwrap().method = CastMethod::Blitz;
    let mut a = game.payment_announcement(item, Counters::default(), None, None);
    a.add_origin_life_cost(3); // Noctis
    a.add_origin_life_cost(2); // Blitz
    a.select_cost(0);
    a.initialize_cast_costs(false);
    let goal = game.funding_goal(&a);
    game.state.players[p.index()].life = 1;
    // The two payments need five life in all. A single Henge gains two
    // unless The Wind Crystal doubles it. The Sylex forbids either payment.
    for (extra, can_pay) in [
        (None, false),
        (Some("The Wind Crystal"), true),
        (Some("Karn's Sylex"), false),
    ] {
        if let Some(name) = extra {
            put(&mut game, p, name, Zone::Battlefield);
        }
        let check = |current: &Game, payable| {
            let mut world = FundingState::from_game(current, &goal);
            world.set_purpose(current.purpose_for_item(&a.item));
            world.set_payment_context(&a);
            check_manual_life_payment(&world, &goal, source, henge, payable);
        };
        check(&game, false);
        let mut actual = game.clone();
        let gain = Action::ActivateMana {
            card: henge,
            ability: 0,
            counter_payment: Counters::default(),
            payment: [0; 6],
            production: [0, 0, 0, 0, 2, 0],
        };
        act(&mut actual, gain.clone());
        assert_eq!(
            actual.state.players[p.index()].life,
            if extra.is_some() { 5 } else { 3 }
        );
        reject(&mut actual, gain);
        check(&actual, can_pay);
    }
}

fn check_ordered_spell_life(name: &str, method: CastMethod, fee: u32, grant: Option<&str>) {
    let p = Player::P0;
    let (mut game, source) = free_filter(p);
    if let Some(grant) = grant {
        put(&mut game, p, grant, Zone::Battlefield);
    }
    let henge = put(&mut game, p, "The Great Henge", Zone::Battlefield);
    let card = put(&mut game, p, name, Zone::Graveyard);
    let mut item = game.cast_preview(
        p,
        card,
        Zone::Graveyard,
        game.object_ref(card),
        game.state.next_stack_id,
        [0; 6],
    );
    item.cast.as_mut().unwrap().method = method;
    let mut a = game.payment_announcement(item, Counters::default(), None, None);
    if method == CastMethod::Blitz {
        // Noctis adds three life alongside the selected blitz cost.
        a.add_origin_life_cost(fee);
        a.select_cost(0);
    } else {
        let index = (0..a.cost_options().count())
            .find(|&i| a.phyrexian_spell_life_for_index(i) == Some(fee))
            .unwrap();
        a.select_cost(index);
    }
    a.initialize_cast_costs(convoke::item_cost_potential(&game, &a.item));
    let goal = game.funding_goal(&a);
    for mut game in mana_inventories(game, p) {
        for (life, tapped) in [(fee, true), (fee - 1, true), (fee - 1, false)] {
            game.state.players[p.index()].life = i128::from(life);
            game.state.objects[henge as usize].tapped = tapped;
            let mut world = FundingState::from_game_with_convoke(
                &game,
                &goal,
                convoke::item_potential(&game, &a.item),
            );
            world.set_purpose(game.purpose_for_item(&a.item));
            world.set_payment_context(&a);
            assert!(
                world
                    .cast_costs
                    .as_deref()
                    .is_some_and(|c| !c.clauses.is_empty())
            );
            assert_eq!(world.has_contributions(), grant.is_some());
            check_manual_life_payment(&world, &goal, source, henge, life >= fee);
        }
    }
}

#[test]
fn a_free_filter_cannot_replace_ordered_spell_life() {
    check_ordered_spell_life(
        "Jace, the Perfected Mind",
        CastMethod::GrantedMayhem,
        2,
        None,
    );
    check_ordered_spell_life("Girder Goons", CastMethod::Blitz, 3, None);
}

#[test]
fn a_free_filter_cannot_replace_life_with_convoke() {
    check_ordered_spell_life(
        "Girder Goons",
        CastMethod::Blitz,
        3,
        Some("Eirdu, Carrier of Dawn"),
    );
}

#[test]
fn a_free_filter_cannot_replace_life_with_improvise() {
    check_ordered_spell_life(
        "Jace, the Perfected Mind",
        CastMethod::GrantedMayhem,
        2,
        Some("Ironheart, Clever Champion"),
    );
}

#[test]
fn a_free_filter_cannot_replace_dawnhand_counters_or_blitz_life() {
    let p = Player::P0;
    let (mut game, source) = free_filter(p);
    let dawnhand = put(&mut game, p, "Dawnhand Dissident", Zone::Battlefield);
    let henge = put(&mut game, p, "The Great Henge", Zone::Battlefield);
    let opponent = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    game.add_counter(opponent, CounterKind::PlusOne, 1);
    // A counter on our noncreature is no more useful than the opponent's.
    game.add_counter(henge, CounterKind::PlusOne, 1);
    let card = put(&mut game, p, "Tenacious Underdog", Zone::Exile);
    let mut item = game.cast_preview(
        p,
        card,
        Zone::Exile,
        game.object_ref(card),
        game.state.next_stack_id,
        [0; 6],
    );
    item.cast.as_mut().unwrap().method = CastMethod::Blitz;
    let mut a = game.payment_announcement(item, Counters::default(), None, Some(3));
    a.add_origin_life_cost(2);
    a.select_cost(0);
    a.initialize_cast_costs(false);
    let goal = game.funding_goal(&a);
    for game in mana_inventories(game, p) {
        for (life, counters, tapped) in [
            (2, 3, true),
            (1, 3, true),
            (1, 3, false),
            (20, 2, true),
            (20, 2, false),
        ] {
            let mut current = game.clone();
            current.state.objects[henge as usize].tapped = tapped;
            current.state.players[p.index()].life = life;
            current.add_counter(dawnhand, CounterKind::PlusOne, counters);
            let mut world = FundingState::from_game(&current, &goal);
            world.set_purpose(current.purpose_for_item(&a.item));
            world.set_payment_context(&a);
            // The Henge can gain life but cannot supply counters.
            check_manual_life_payment(&world, &goal, source, henge, life >= 2 && counters >= 3);
        }
    }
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
    check_manual_filter(&world, &goal, source, "a prohibited sacrifice");
    put(&mut game, p, "Castle Garenbrig", Zone::Battlefield);
    let world = FundingState::from_game(&game, &goal);
    check_manual_filter(
        &world,
        &goal,
        source,
        "a prohibited sacrifice with deferred mana",
    );
    put(&mut game, p, "The Great Henge", Zone::Battlefield);
    let world = FundingState::from_game(&game, &goal);
    check_manual_filter(
        &world,
        &goal,
        source,
        "a life-gaining tap cannot remove a prohibition",
    );
    assert!(!world.reachable(&goal));
    let activation = Action::AnnounceActivate {
        card: charge,
        ability: 0,
        counter_payment: Counters::default(),
    };
    reject(&mut game, activation.clone());
    // Float the full price. With the prohibition still in place,
    // the self-sacrifice remains illegal.
    for i in 0..8 {
        let mut production = [0; 6];
        production[if i == 0 { 0 } else { 2 }] = 1;
        act(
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
        check_manual_filter(&world, &snow, source, finite);
        rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.set(0);
        assert!(!world.reachable(&snow));
        assert!(
            rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.get() <= 36,
            "{finite} used {} states",
            rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.get()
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
    check_manual_filter(&world, &goal, source, "a second Treasure");
    put(&mut game, p, "Castle Garenbrig", Zone::Battlefield);
    let mut world = spell_world(&game, rhox, &goal);
    world.set_purpose(Purpose::Spell(spell));
    check_manual_filter(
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
        None,
        |next| {
            count += 1;
            next.reachable(&goal)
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
    assert!(
        world
            .moves(&goal)
            .iter()
            .all(|step| !step.has_pending_cost())
    );
    check_manual_filter(&world, &goal, source, "mixed inventory");
    rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.set(0);
    assert!(!world.reachable(&goal));
    assert!(rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.get() <= 6);
    let bear = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let aura = put(&mut game, p, "Kenrith's Transformation", Zone::Battlefield);
    game.state.objects[aura as usize].attached_to = Some(game.object_ref(bear));
    assert!(game.has_subtype(bear, "Elk"));
    let world = FundingState::from_game(&game, &goal);
    check_manual_filter(&world, &goal, source, "a nonproducing Aura");
    assert!(!world.reachable(&goal));
    put(&mut game, p.other(), "Tyvar Kell", Zone::Battlefield);
    let world = FundingState::from_game(&game, &goal);
    check_manual_filter(&world, &goal, source, "an opposing static mana grant");
    assert!(!world.reachable(&goal));
    put(&mut game, p, "Snow-Covered Forest", Zone::Battlefield);
    assert!(FundingState::from_game(&game, &goal).reachable(&goal));
}

fn passage_target_game(p: Player) -> Game {
    let mut game = scenario(p.other());
    game.state.priority = p;
    let passage = put(
        &mut game,
        p.other(),
        "Multiversal Passage",
        Zone::Battlefield,
    );
    game.set_entry_value(
        game.object_ref(passage),
        EntryChoiceValue::BasicLandType(rustmage_core::cards::BasicLandType::Plains),
    );
    game
}

#[test]
fn passage_cast_target_checks_share_layers_across_candidates() {
    let p = Player::P0;
    let mut game = passage_target_game(p);
    game.state.players[p.index()].mana = [0; 6];
    let spell = put(&mut game, p, "Three Steps Ahead", Zone::Hand);

    // The copy mode rejects every land. The observation uses three board
    // evaluations plus one cast each for mode eligibility and tiered funding.
    let mut lands = 1;
    let counts = [15, 29].map(|size| {
        while lands < size {
            let island = put(&mut game, p, "Island", Zone::Battlefield);
            game.state.objects[island as usize].tapped = true;
            put(&mut game, p.other(), "Plains", Zone::Battlefield);
            lands += 2;
        }
        let saved = game.snapshot();
        let before = ability_evaluation::EVALUATION_COUNT.get();
        let view = game.observe(p);
        let evaluations = ability_evaluation::EVALUATION_COUNT.get() - before;
        assert_eq!(view.actions, [Action::Concede, Action::Pass]);
        assert!(!view.manual_actions);
        assert_eq!(game.snapshot(), saved);
        eprintln!("{size} lands took {evaluations} evaluations");
        evaluations
    });
    assert_eq!(counts[0], counts[1]);
    assert!(counts[0] <= 5);

    // The draw mode remains legal when the player can pay for it.
    game.state.players[p.index()].mana = [0, 3, 0, 0, 0, 0];
    assert!(
        game.legal_actions()
            .contains(&Action::AnnounceCast { card: spell })
    );
}

#[test]
fn passage_cast_target_checks_reuse_layers_for_target_discounts() {
    let p = Player::P0;
    let mut game = passage_target_game(p);
    let spell = put(&mut game, p, "Seized from Slumber", Zone::Hand);
    let tapped = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    game.state.objects[tapped as usize].tapped = true;
    let mut creatures = 1;
    let counts = [4, 32].map(|size| {
        while creatures < size {
            put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
            creatures += 1;
        }
        let payment = [1, 0, 0, 0, 0, 1];
        [[0; 6], payment].map(|mana| {
            game.state.players[p.index()].mana = mana;
            let before = ability_evaluation::EVALUATION_COUNT.get();
            let menu = game.legal_action_space();
            let evaluations = ability_evaluation::EVALUATION_COUNT.get() - before;
            assert!(!menu.manual_actions);
            if mana == payment {
                assert_eq!(
                    menu.choices,
                    [
                        Action::Concede,
                        Action::Pass,
                        Action::AnnounceCast { card: spell },
                        Action::Cast {
                            card: spell,
                            target: Some(Target::Card(tapped)),
                            payment
                        },
                    ]
                );
            } else {
                assert_eq!(menu.choices, [Action::Concede, Action::Pass]);
            }
            evaluations
        })
    });
    assert_eq!(counts[0], counts[1]);
    assert!(counts[0].into_iter().all(|count| count <= 4));
}

#[test]
fn nested_cast_target_checks_restore_the_outer_projection() {
    let p = Player::P0;
    let mut game = passage_target_game(p);
    let hand = put(&mut game, p, "Plummet", Zone::Hand);
    let grave = put(&mut game, p, "Plummet", Zone::Graveyard);
    for _ in 0..6 {
        put(&mut game, p, "Forest", Zone::Graveyard);
    }
    let flyers = [(); 2].map(|_| {
        Target::Card(put(
            &mut game,
            p,
            "Theorix Metamage // Omit Variables",
            Zone::Battlefield,
        ))
    });
    // This flier has hexproof in both projections.
    put(&mut game, p.other(), "Stoic Sphinx", Zone::Battlefield);
    let spell = game.object_view(hand).card;
    let (plan, _) = spell.spell_program(None).unwrap();
    let rule = plan.single().unwrap().rule;
    let mut seen = Vec::new();
    let before = ability_evaluation::EVALUATION_COUNT.get();
    game.visit_cast_targets(rule, p, game.object_ref(hand), spell, |target| {
        if seen.is_empty() {
            // Casting the other copy leaves six cards in the graveyard, so
            // both Theorix creatures lose flying only in the nested scan.
            assert!(!game.cast_targets_available(plan, p, game.object_ref(grave)));
        }
        seen.push(target);
        false
    });
    assert_eq!(seen, flyers);
    assert_eq!(ability_evaluation::EVALUATION_COUNT.get() - before, 2);
}

#[test]
fn one_priority_menu_shares_current_layers_across_all_mana_sources() {
    let p = Player::P0;
    let mut game = scenario(p);
    let bear = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let change = put(&mut game, p, "Kenrith's Transformation", Zone::Hand);
    cast(&mut game, change, Some(Target::Card(bear)));
    settle(&mut game);
    // The draw put a Forest in hand. No spell or source costs need
    // hypothetical worlds here. The number of taps can grow freely.
    let count = || ability_evaluation::EVALUATION_COUNT.with(std::cell::Cell::get);
    let mut lands = Vec::new();
    for size in [4, 64, 256] {
        while lands.len() < size {
            lands.push(put(&mut game, p, "Forest", Zone::Battlefield));
        }
        let before = count();
        let actions = game.legal_actions();
        let reads = count() - before;
        let taps: Vec<_> = actions
            .iter()
            .filter_map(|action| match action {
                Action::TapMana { card } => Some(*card),
                _ => None,
            })
            .collect();
        assert_eq!(taps, lands);
        assert!(
            reads <= 1,
            "{size} taps evaluated the current layers {reads} times"
        );

        // An early return and a different game must not retain stale layers.
        let mut child = game.clone();
        act(
            &mut child,
            Action::TapMana {
                card: lands[size - 1],
            },
        );
        assert!(!child.legal_actions().contains(&Action::TapMana {
            card: lands[size - 1]
        }));
        child.move_object(change, Zone::Graveyard);
        assert!(!child.has_subtype(bear, "Elk"));
        assert_eq!(game.legal_actions(), actions);
        assert!(game.has_subtype(bear, "Elk"));
    }
}

#[test]
fn snow_attachments_are_type_facts_even_when_layer_six_is_active() {
    let p = Player::P0;
    let mut game = scenario(p);
    let bear = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let change = put(&mut game, p, "Kenrith's Transformation", Zone::Hand);
    cast(&mut game, change, Some(Target::Card(bear)));
    settle(&mut game);
    assert!(game.has_subtype(bear, "Elk"));
    let land = put(&mut game, p, "Forest", Zone::Battlefield);
    let aura = put(&mut game, p, "Glittering Frost", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(land)));
    settle(&mut game);
    // Snow is an input to conditions evaluated in layer six.
    let count = || ability_evaluation::EVALUATION_COUNT.with(std::cell::Cell::get);
    let before = count();
    assert!(ability_world::CharacteristicWorld::snow(&game, land));
    assert!(!ability_world::CharacteristicWorld::snow(&game, bear));
    assert_eq!(count() - before, 0);
    game.move_object(aura, Zone::Graveyard);
    assert!(!ability_world::CharacteristicWorld::snow(&game, land));
}
#[test]
fn a_snow_renewal_can_pay_after_ordinary_mana_covers_the_numeric_cost() {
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
    let activate = Action::AnnounceActivate {
        card: spirit,
        ability: 0,
        counter_payment: Counters::default(),
    };
    for card in [ordinary, snow, snow] {
        reject(&mut game, activate.clone());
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
    let world = FundingState::from_game(&game, &goal);
    assert!(world.reachable(&goal));
    iko::branch(&mut game, activate);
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
            rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.set(0);
            assert!(!world.reachable(&goal));
            assert!(rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.get() == 0);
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
        !g.legal_actions()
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
fn food_costs_do_not_enter_payment_queries_and_each_goose_remains_playable() {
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
        // An opponent's Food and our Food both leave exactly two Islands.
        assert_eq!(moves.len(), 2);
        assert!(
            reads <= 2,
            "listing payments took {reads} layer evaluations"
        );
        let start = count();
        let affordable = world.reachable(&goal);
        let checks = count() - start;
        assert!(!affordable);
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
    reject(&mut game, Action::AnnounceCast { card: spell });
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
    // A standalone activation can make any color. Each Goose can
    // defer the decision until after the Food payment.
    for goose in geese {
        for color in 0..6 {
            let mut production = [0; 6];
            if color < 5 {
                production[color] = 1;
            }
            assert!(offered.contains(&(goose, production)), "{offered:?}");
        }
    }
    assert_eq!(offered.len(), 18);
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
    rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.set(0);
    assert!(!world.reachable(&goal));
    assert!(
        rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.get() == 0,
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
        assert!(!world.reachable(&goal));
        reject(&mut g, start.clone());
        let cast = |g: &mut Game| {
            iko::branch(g, start.clone());
            act(g, Action::ChooseX { value: 0 });
            if g.legal_actions().contains(&Action::FinishTargets) {
                act(g, Action::FinishTargets);
            }
        };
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
            let mut white = late.clone();
            iko::branch(
                &mut white,
                Action::ChooseMana {
                    production: [1, 0, 0, 0, 0, 0],
                },
            );
            reject(&mut white, start.clone());
            iko::branch(&mut late, Action::ChooseMana { production: blue });
            assert_eq!(late.object_view(egg).zone, Zone::Graveyard);
            cast(&mut late);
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
        cast(&mut g);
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
        assert!(!world.reachable(&goal), "{benefactor}");
        reject(&mut g, Action::AnnounceCast { card });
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
        assert!(
            spell_world(&g, card, &goal).reachable(&goal),
            "{benefactor}"
        );
        act(&mut g, Action::AnnounceCast { card });
        act(&mut g, Action::ChooseX { value: gain });
        if g.legal_actions().contains(&Action::FinishTargets) {
            act(&mut g, Action::FinishTargets);
        }
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    }
}

#[test]
fn raw_cast_and_activation_check_only_the_supplied_distribution() {
    let p = Player::P0;
    let mut game = scenario(p);
    let giant = put(&mut game, p, "Hill Giant", Zone::Hand);
    let glass = put(&mut game, p, "Magnifying Glass", Zone::Battlefield);
    game.state.players[p.index()].mana = [4; 6];
    let menu = game.legal_actions();
    let before = game.snapshot();
    for proposed in [
        Action::Cast {
            card: giant,
            target: None,
            payment: [3, 0, 0, 1, 0, 0],
        },
        Action::Cast {
            card: giant,
            target: None,
            payment: [4, 0, 0, 0, 0, 0],
        },
        Action::Activate {
            card: glass,
            ability: 1,
            target: None,
            counter_payment: Counters::default(),
            payment: [4, 0, 0, 0, 0, 0],
        },
        Action::Activate {
            card: glass,
            ability: 1,
            target: None,
            counter_payment: Counters::default(),
            payment: [u32::MAX; 6],
        },
    ] {
        let expected = menu.contains(&proposed);
        let mut visited = 0;
        let found = game.visit_unfiltered_actions(
            &std::cell::Cell::new(0),
            Some(&proposed),
            &mut false,
            &mut |action| {
                if matches!(action, Action::Cast { .. } | Action::Activate { .. }) {
                    visited += 1;
                }
                action == proposed
            },
        );
        assert_eq!(found, expected, "{proposed:?}");
        assert_eq!(visited, usize::from(expected), "checking {proposed:?}");
        let mut branch = game.clone();
        if expected {
            let mut indexed = game.clone();
            let i = menu.iter().position(|a| *a == proposed).unwrap();
            indexed.apply_index(p, indexed.revision(), i).unwrap();
            act(&mut branch, proposed);
            assert_eq!(branch.snapshot(), indexed.snapshot());
        } else {
            reject(&mut branch, proposed);
            assert_eq!(branch.snapshot(), before);
        }
    }
    assert_eq!(
        menu.iter()
            .filter(|a| matches!(a,Action::Cast{card,..} if *card==giant))
            .count(),
        56
    );
    assert_eq!(
        menu.iter()
            .filter(|a| matches!(a,Action::Activate{card,ability:1,..} if *card==glass))
            .count(),
        126
    );
    assert_eq!(game.snapshot(), before);
}

#[test]
fn equivalent_spells_after_the_first_eight_share_one_affordability_check() {
    use rustmage_core::engine::funding::TEST_SOURCE_PROBES;
    let p = Player::P1;
    let mut game = scenario(p);
    game.state.players[p.index()].mana = [0; 6];
    for _ in 0..6 {
        put(&mut game, p, "Forest", Zone::Battlefield);
    }
    for name in [
        "Llanowar Elves",
        "Savannah Lions",
        "Hill Giant",
        "Serra Angel",
        "Bear Cub",
        "Colossal Dreadmaw",
        "Shivan Dragon",
        "Opt",
        "Divination",
    ] {
        put(&mut game, p, name, Zone::Hand);
    }
    let mut bears = Vec::new();
    for count in [1, 32, 192] {
        while bears.len() < count {
            bears.push(put(&mut game, p, "Grizzly Bears", Zone::Hand));
        }
        let before = game.snapshot();
        TEST_SOURCE_PROBES.set(0);
        let space = game.legal_action_space();
        let probes = TEST_SOURCE_PROBES.get();
        assert!(!space.manual_actions, "incomplete menu for {count} copies");
        assert_eq!(
            probes, 1,
            "one Forest class for the entire menu with {count} copies"
        );
        let offered = space
            .choices
            .iter()
            .filter_map(|a| match a {
                Action::AnnounceCast { card } if *card >= bears[0] => Some(*card),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(offered, bears);
        assert_eq!(game.snapshot(), before);
    }
}

#[test]
fn priority_inventory_keeps_goal_specific_storage_amounts_separate() {
    use rustmage_core::engine::funding::TEST_SOURCE_PROBES;
    let p = Player::P0;
    for (storage, probes) in [(64, 1), (65, 2)] {
        let mut game = scenario(p);
        game.state.players[p.index()].mana = [0; 6];
        let land = put(&mut game, p, "Mage-Ring Network", Zone::Battlefield);
        game.add_counter(land, CounterKind::Storage, storage);
        let before = game.snapshot();
        for costs in [[3, 7], [7, 3]] {
            TEST_SOURCE_PROBES.set(0);
            ability_evaluation::during_visit(&game, || {
                for cost in costs {
                    assert!(game.can_fund(spell_goal(p, [0; 6], cost)));
                }
            });
            assert_eq!(TEST_SOURCE_PROBES.get(), probes, "{storage} counters");
            assert_eq!(game.snapshot(), before);
        }
    }
}

#[test]
fn priority_inventory_prices_restricted_mana_for_each_spell() {
    use rustmage_core::cards::CreatureType;
    use rustmage_core::engine::funding::TEST_SOURCE_PROBES;
    let p = Player::P0;
    for bear_first in [false, true] {
        let mut g = scenario(p);
        g.state.players[p.index()].mana = [0; 6];
        let cavern = put(&mut g, p, "Cavern of Souls", Zone::Battlefield);
        g.set_entry_value(
            g.object_ref(cavern),
            EntryChoiceValue::CreatureType(CreatureType::from_name("Bear").unwrap()),
        );
        let plains = put(&mut g, p, "Plains", Zone::Battlefield);
        let mut spells = ["Grizzly Bears", "Llanowar Elves"];
        if !bear_first {
            spells.reverse();
        }
        let cards = spells.map(|name| put(&mut g, p, name, Zone::Hand));
        let bear = Action::AnnounceCast {
            card: cards[usize::from(!bear_first)],
        };
        let elf = Action::AnnounceCast {
            card: cards[usize::from(bear_first)],
        };
        let before = g.snapshot();
        TEST_SOURCE_PROBES.set(0);
        let menu = g.legal_action_space();
        let probes = TEST_SOURCE_PROBES.get();
        assert!(!menu.manual_actions);
        assert!(menu.choices.contains(&bear));
        assert!(!menu.choices.contains(&elf));
        assert_eq!(g.snapshot(), before);
        iko::branch(&mut g.clone(), bear.clone());
        reject(&mut g, elf);
        let mut child = g.clone();
        act(&mut child, Action::TapMana { card: plains });
        child.state.players[p.index()].mana = [0; 6];
        assert!(!child.legal_actions().contains(&bear));
        assert_eq!(g.legal_actions(), menu.choices);
        assert_eq!(probes, 2, "one inventory of two lands for both spells");
    }
}

#[test]
fn priority_activations_share_only_the_unmodified_characteristics() {
    let p = Player::P0;
    let mut game = scenario(p);
    let bear = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let aura = put(&mut game, p, "Kenrith's Transformation", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(bear)));
    settle(&mut game);
    game.state.players[p.index()].mana = [0; 6];
    let forest = put(&mut game, p, "Forest", Zone::Battlefield);
    let lands = [(); 4].map(|_| put(&mut game, p, "Mishra's Foundry", Zone::Battlefield));
    use rustmage_core::engine::funding::TEST_SOURCE_PROBES;
    TEST_SOURCE_PROBES.set(0);
    let before = ability_evaluation::EVALUATION_COUNT.get();
    let actions = game.legal_actions();
    let reads = ability_evaluation::EVALUATION_COUNT.get() - before;
    assert_eq!(
        TEST_SOURCE_PROBES.get(),
        4,
        "check the four identical Foundries as one class and the other three permanents separately"
    );
    for card in lands {
        assert!(
            actions
                .iter()
                .any(|a| matches!(a,Action::AnnounceActivate {card:id,ability:1,..} if *id==card))
        );
    }
    assert!(actions.contains(&Action::TapMana { card: forest }));
    assert!(reads <= 2, "{reads} full evaluations for four activations");
}

fn priority_activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

#[test]
fn priority_source_taps_are_excluded_per_proposal() {
    use funding::TEST_SOURCE_PROBES;
    let p = Player::P0;
    for spell_first in [true, false] {
        let mut g = scenario(p);
        g.state.players[p.index()].mana = [0; 6];
        let spell = spell_first.then(|| put(&mut g, p, "Solemn Simulacrum", Zone::Hand));
        let ports = [(); 4].map(|_| put(&mut g, p, "Fountainport", Zone::Battlefield));
        let card = spell.unwrap_or_else(|| put(&mut g, p, "Solemn Simulacrum", Zone::Hand));
        let before = g.snapshot();
        TEST_SOURCE_PROBES.set(0);
        let menu = g.legal_action_space();
        let probes = TEST_SOURCE_PROBES.get();
        assert!(!menu.manual_actions);
        assert!(menu.choices.contains(&Action::AnnounceCast { card }));
        for port in ports {
            // Pay three using the other ports. The fourth mana would require
            // tapping the same permanent twice, even on a copied mode.
            let fish = priority_activation(port, 2);
            let treasure = priority_activation(port, 3);
            assert!(menu.choices.contains(&fish));
            assert!(!menu.choices.contains(&treasure));
            iko::branch(&mut g.clone(), fish);
            reject(&mut g, treasure);
        }
        assert_eq!(g.snapshot(), before);
        assert_eq!(
            probes, 1,
            "one equivalent producer class, spell first = {spell_first}"
        );
    }
}

#[test]
fn priority_artifact_activations_reuse_their_own_producers() {
    use funding::TEST_SOURCE_PROBES;
    let p = Player::P0;
    let mut g = scenario(p);
    g.state.players[p.index()].mana = [0; 6];
    let cards = [(); 3].map(|_| put(&mut g, p, "Candy Trail", Zone::Battlefield));
    for _ in 0..2 {
        put(&mut g, p, "Forest", Zone::Battlefield);
    }
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    TEST_SOURCE_PROBES.set(0);
    let menu = g.legal_action_space();
    assert!(!menu.manual_actions);
    assert!(menu.choices.contains(&Action::AnnounceCast { card: bear }));
    for card in cards {
        assert!(menu.choices.contains(&priority_activation(card, 0)));
    }
    assert_eq!(
        TEST_SOURCE_PROBES.get(),
        2,
        "one Forest class per projected artifact history"
    );
}

#[test]
fn priority_activation_respects_the_physical_source_window() {
    let p = Player::P0;
    let mut g = scenario(p);
    g.state.players[p.index()].mana = [0; 6];
    let card = put(&mut g, p, "Solemn Simulacrum", Zone::Hand);
    for _ in 0..64 {
        let id = put(&mut g, p, "Forest", Zone::Battlefield);
        g.state.objects[id as usize].tapped = true;
    }
    let ports = [(); 4].map(|_| put(&mut g, p, "Fountainport", Zone::Battlefield));
    let menu = g.legal_action_space();
    assert!(!menu.manual_actions);
    assert!(menu.choices.contains(&Action::AnnounceCast { card }));
    for port in ports {
        assert!(!menu.choices.contains(&priority_activation(port, 2)));
        reject(&mut g, priority_activation(port, 2));
    }
}

#[test]
fn priority_prices_the_announced_and_direct_activation_once() {
    let p = Player::P0;
    let mut g = scenario(p);
    let card = put(&mut g, p, "Candy Trail", Zone::Battlefield);
    tax_activations(&mut g, p, "Candy Trail");
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 4];
    Game::take_activation_tax_provider_rows();
    let actions = g.legal_actions();
    let rows = Game::take_activation_tax_provider_rows();
    assert!(actions.contains(&priority_activation(card, 0)));
    let direct = |amount| Action::Activate {
        card,
        ability: 0,
        target: None,
        payment: [0, 0, 0, 0, 0, amount],
        counter_payment: Counters::default(),
    };
    assert!(actions.contains(&direct(4)));
    reject(&mut g, direct(2));
    iko::branch(&mut g, direct(4));
    assert_eq!(rows, 1, "one scan of the named activation tax");
}

#[test]
fn priority_tap_keeps_the_reserved_sacrifice() {
    use funding::TEST_SOURCE_PROBES;
    let p = Player::P0;
    let mut g = scenario(p);
    g.state.players[p.index()].mana = [0; 6];
    let ports = [(); 2].map(|_| put(&mut g, p, "Fountainport", Zone::Battlefield));
    g.create_tokens(p, Card::from_catalogue_id(5302), 1, false); // Treasure
    let draw = priority_activation(ports[0], 1);
    let actions = g.legal_actions();
    // The one Treasure cannot pay for the mana and the sacrifice.
    assert!(!actions.contains(&draw));
    reject(&mut g, draw.clone());
    put(&mut g, p, "Forest", Zone::Battlefield);
    TEST_SOURCE_PROBES.set(0);
    let actions = g.legal_actions();
    let probes = TEST_SOURCE_PROBES.get();
    for port in ports {
        assert!(actions.contains(&priority_activation(port, 1)));
        assert!(actions.contains(&priority_activation(port, 2)));
        assert!(!actions.contains(&priority_activation(port, 3)));
    }
    iko::branch(&mut g, draw);
    assert!(probes <= 4, "{probes} probes for the same four permanents");
}

#[test]
fn observation_reuses_unchanged_characteristics_across_decisions() {
    let p = Player::P0;
    let mut game = scenario(p);
    let bear = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let forest = put(&mut game, p, "Forest", Zone::Battlefield);
    let hidden = put(&mut game, p, "Island", Zone::Hand);

    let first = game.observe(p);
    assert_eq!(first.objects.len(), 3);
    act(&mut game, Action::Pass);
    Game::take_observed_characteristic_work();
    let second = game.observe(p.other());
    assert_eq!(second.objects.len(), 2);
    assert!(second.objects.iter().all(|row| row.id != hidden));
    assert_eq!(Game::take_observed_characteristic_work(), 0);
    for id in [bear, forest] {
        assert_eq!(
            second.objects.iter().find(|row| row.id == id),
            first.objects.iter().find(|row| row.id == id)
        );
    }
}

#[test]
fn observation_invalidates_only_the_animated_incarnation() {
    use rustmage_core::cards::{
        AnimationCreatureTypes, AnimationDuration, AnimationSpec, Keywords,
    };
    use rustmage_core::engine::characteristic_layers::AnimationTypeMode;
    let p = Player::P0;
    let mut game = scenario(p);
    let first = put(&mut game, p, "Forest", Zone::Battlefield);
    let second = put(&mut game, p, "Forest", Zone::Battlefield);
    let before = game.observe(p).objects;
    let saved = game.snapshot();
    let mut branch = game.clone();
    branch.change_object_form(
        branch.object_ref(first),
        AnimationSpec {
            artifact: false,
            creature_types: AnimationCreatureTypes::Named(&["Elemental"]),
            base: Some((3, 3)),
            keywords: Keywords::FLYING,
            duration: AnimationDuration::Permanent,
        },
        AnimationTypeMode::AddCreature,
    );
    assert_eq!(branch.revision(), game.revision());
    Game::take_observed_characteristic_work();
    let changed = branch.observe(p).objects;
    assert_eq!(Game::take_observed_characteristic_work(), 1);
    assert_eq!(
        changed,
        [branch.object_view(first), branch.object_view(second)]
    );
    assert_eq!(changed[0].kinds & 3, 3);
    assert_eq!(changed[0].power, 3);
    assert!(changed[0].keywords.contains(Keywords::FLYING));
    // An animation can expose an ability witness even on the other Forest.
    // Its types stay fixed. Both complete rows above must match a fresh query.
    assert_eq!(changed[1].kinds, before[1].kinds);
    assert_eq!(changed[1].granted_subtypes, before[1].granted_subtypes);
    assert_eq!(game.observe(p).objects, before);
    branch.restore(&saved).unwrap();
    assert_eq!(branch.observe(p).objects, before);
    iko::branch(&mut branch, Action::TapMana { card: second });
    let tapped = branch.observe(p).objects;
    assert_eq!(tapped[0], before[0]);
    assert!(tapped[1].tapped);
    assert_eq!(tapped[1], branch.object_view(second));
    reject(&mut branch, Action::TapMana { card: second });
    assert_eq!(branch.observe(p).objects, tapped);
}

#[test]
fn observation_rechecks_cross_zone_grants_and_live_stats() {
    let p = Player::P0;
    let mut game = scenario(p);
    let bear = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let hand = put(&mut game, p, "Grizzly Bears", Zone::Hand);
    let grave = put(&mut game, p.other(), "Grizzly Bears", Zone::Graveyard);
    let before = game.observe(p).objects;
    let saved = game.snapshot();
    let nexus = put(&mut game, p, "Maskwood Nexus", Zone::Battlefield);
    let affected = game.observe(p).objects;
    for row in &affected {
        assert_eq!(row, &game.object_view(row.id));
        if row.id != nexus {
            assert_eq!(row.has_subtype("Dragon"), row.id != grave);
        }
    }
    assert!(game.observe(p.other()).objects.iter().all(|o| o.id != hand));
    game.restore(&saved).unwrap();
    assert_eq!(game.observe(p).objects, before);
    game.state.objects[bear as usize].counters.plus_one = 2;
    game.state.objects[grave as usize].counters.plus_one = 1;
    let modified = game.observe(p).objects;
    assert_eq!(modified[0].power, 4);
    assert!(modified[0].power_above_base);
    assert_eq!(modified[1], before[1]);
    assert_eq!(modified[2].power, 3);
    for row in &modified {
        assert_eq!(row, &game.object_view(row.id));
    }
}

#[test]
fn observation_skips_copy_and_face_down_characteristics() {
    let p = Player::P0;
    let mut game = scenario(p);
    let original = put(&mut game, p, "Forest", Zone::Battlefield);
    let before = game.observe(p).objects;
    let mut branch = game.clone();
    let mut recipe = CopyRecipe::new(Card::Forest);
    recipe.overrides = Some(CopyOverrides {
        kinds: Some(2 | 16),
        ..CopyOverrides::NONE
    });
    branch.set_copy_recipe(branch.object_ref(original), recipe);
    let copy = branch.observe(p).objects;
    assert_eq!(copy[0], branch.object_view(original));
    assert_ne!(copy[0].kinds, before[0].kinds);

    let hidden = put(&mut game, p, "Forest", Zone::Library);
    let entry = game.manifest_entry(game.object_ref(hidden), p).unwrap();
    game.stage_entries(vec![entry], None);
    assert!(!game.advance_entries());
    let visible = game.observe(p.other()).objects;
    assert_eq!(visible[0], before[0]);
    assert_eq!(visible[1], game.object_view(hidden));
    assert_eq!(visible[1].kinds, 1);
    assert_ne!(visible[1].name, before[0].name);
}

#[test]
fn object_store_keeps_clean_blocks_shared_on_point_writes() {
    let p = Player::P0;
    let mut game = scenario(p);
    let land = put(&mut game, p, "Forest", Zone::Battlefield);
    for _ in 0..96 {
        put(&mut game, p, "Forest", Zone::Library);
    }
    let far = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let original = game.observe(p).objects;
    let saved = game.snapshot();
    let mut child = game.clone();
    let shared = |other: &Game, id: CardId| {
        std::ptr::eq(
            &other.state.objects[id as usize],
            &game.state.objects[id as usize],
        )
    };
    assert!(shared(&child, land) && shared(&child, far));
    child.state.objects[land as usize].tapped = true;
    assert!(!shared(&child, land));
    assert!(shared(&child, far), "a point write copied unrelated rows");
    assert!(child.observe(p).objects[0].tapped);
    assert_eq!(game.observe(p).objects, original);
    child.restore(&saved).unwrap();
    assert_eq!(child.observe(p).objects, original);
    assert!(shared(&child, land) && shared(&child, far));

    // A payment preview carries the full resource list. Only the block
    // containing the projected departure needs to detach from the parent.
    let payment = FundingState::from_game(&game, &spell_goal(p, [0; 6], 1));
    let preview = payment.projected_event_game();
    assert!(shared(&preview, land) && shared(&preview, far));
    assert!(
        payment.cost_departures(&[game.object_ref(land)], Zone::Graveyard, &mut |next| {
            let preview = next.projected_event_game();
            assert_eq!(preview.object_view(land).zone, Zone::Graveyard);
            assert!(!shared(&preview, land));
            assert!(shared(&preview, far));
            true
        })
    );
    assert_eq!(game.snapshot(), saved);
}

#[test]
fn object_indexes_refresh_changed_rows_across_forks_and_zone_moves() {
    let p = Player::P0;
    let mut game = scenario(p);
    for _ in 0..14 {
        put(&mut game, p, "Forest", Zone::Library);
    }
    let neighbor = put(&mut game, p.other(), "Forest", Zone::Hand);
    let left = put(&mut game, p, "Forest", Zone::Battlefield);
    let right = put(&mut game, p.other(), "Island", Zone::Hand);
    assert_eq!([left, right], [31, 32]);
    let saved = game.snapshot();
    let parent = game.observe(p).objects;
    assert_eq!(parent.len(), 1);
    assert_eq!(game.snapshot(), saved);
    let mut child = game.clone();
    Game::take_indexed_object_work();
    child.state.objects[neighbor as usize].owner = p;
    child.state.objects[left as usize].zone = Zone::Hand;
    child.state.objects[left as usize].tapped = true;
    child.state.objects.get_mut(right as usize).unwrap().zone = Zone::Graveyard;
    assert_eq!(child.hand_count(p), 2);
    assert_eq!(child.hand_count(p.other()), 0);
    assert_eq!(Game::take_indexed_object_work(), 3);
    let visible = child.observe(p.other());
    assert_eq!(visible.objects, [child.object_view(right)]);
    assert_eq!(visible.players[p.index()].hand_count, 2);
    assert_eq!(
        child.observe(p).objects,
        [
            child.object_view(neighbor),
            child.object_view(left),
            child.object_view(right)
        ]
    );
    assert_eq!(game.observe(p).objects, parent);
    assert_eq!(Game::take_indexed_object_work(), 0);
    child.restore(&saved).unwrap();
    assert_eq!(child.observe(p).objects, parent);
    assert_eq!(child.observe(p.other()).objects.len(), 3);
    assert_eq!(child.snapshot(), saved);
}

#[test]
fn object_indexes_track_partial_blocks_pop_reuse_and_bulk_edits() {
    let p = Player::P0;
    let mut game = scenario(p);
    for i in 16..161 {
        let card = put(&mut game, p, "Forest", Zone::Hand);
        assert_eq!(card as usize, i);
    }
    let saved = game.snapshot();
    let view = game.observe(p);
    assert_eq!(view.objects.len(), 145);
    assert_eq!(view.players[0].hand_count, 145);
    for expected in (126..161).rev() {
        game.state.objects.pop().unwrap();
        assert_eq!(game.hand_count(p), expected - 16);
    }
    for slot in 126..=128 {
        assert_eq!(
            put(&mut game, p.other(), "Island", Zone::Graveyard) as usize,
            slot
        );
    }
    for row in game.state.objects.iter_mut().skip(16).take(110) {
        row.zone = Zone::Graveyard;
    }
    let after = game.observe(p.other());
    assert_eq!(after.objects.len(), 113);
    assert_eq!(after.players[0].hand_count, 0);
    for (i, row) in after.objects.iter().enumerate() {
        assert_eq!(row.id as usize, i + 16);
        assert_eq!(row, &game.object_view(row.id));
    }
    game.restore(&saved).unwrap();
    assert_eq!(game.observe(p).objects, view.objects);
    assert!(game.observe(p.other()).objects.is_empty());
    assert_eq!(game.snapshot(), saved);
}

#[test]
fn indexed_hand_counts_charge_the_same_pass_on_cold_and_warm_reads() {
    let p = Player::P0;
    let mut game = scenario(p);
    put(&mut game, p, "Forest", Zone::Hand);
    let rows = game.state.objects.len();
    for _ in 0..2 {
        Game::limit_next_legality_check(rows - 1);
        assert_eq!(game.check_work(|| game.hand_count(p)), None);
        Game::limit_next_legality_check(rows);
        assert_eq!(game.check_work(|| game.hand_count(p)), Some(1));
    }
}

#[test]
fn indexed_funding_merges_a_reserved_library_card_in_slot_order() {
    use rustmage_core::cards::{AdditionalCost, EffectChoiceKind, SacrificeFilter};
    let p = Player::P0;
    let mut game = scenario(p);
    let before = put(&mut game, p, "Forest", Zone::Battlefield);
    for _ in 0..15 {
        put(&mut game, p, "Island", Zone::Library);
    }
    let top = put(&mut game, p, "Grizzly Bears", Zone::Library);
    let after = put(&mut game, p, "Forest", Zone::Battlefield);
    let mut goal = spell_goal(p, [0; 6], 0);
    let ids = |goal: &FundingGoal| {
        FundingState::from_game(&game, goal)
            .resources
            .iter()
            .map(|r| r.id)
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(&goal), [before, after]);
    goal.reserve = Some((
        game.object_ref(top),
        AdditionalCost {
            kind: EffectChoiceKind::Sacrifice,
            filter: SacrificeFilter::ANY,
        },
    ));
    assert_eq!(ids(&goal), [before, top, after]);
    assert_eq!(game.observe(p.other()).objects.len(), 2);
}
