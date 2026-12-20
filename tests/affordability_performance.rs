//! Regression traces from issue #684 and exact fixed-world pruning witnesses.
#[path = "support/iko.rs"]
mod iko;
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
