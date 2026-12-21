//! Payment bounds and real interaction after spending or reserving a land.
use crate::support::*;
use rustmage::{AutoTapOptions, AutoTapStatus};
use rustmage_core::engine::funding::{FundingGoal, FundingState, planner::TEST_FUNDING_EXPANSIONS};
use rustmage_core::engine::*;

pub(super) fn rhythm_funding(g: &Game, card: CardId, x: u32) -> (FundingState<'_>, FundingGoal) {
    let actor = g.actor().unwrap();
    let definition = g.state.objects[card as usize].card;
    let goal = FundingGoal {
        actor,
        required: definition.cost().0,
        generic: x,
        reserve: None,
        source: None,
    };
    let mut world = FundingState::from_game(g, &goal);
    world.set_purpose(g.spell_mana_purpose_for_card(actor, card, definition));
    (world, goal)
}

#[test]
fn natures_rhythm_with_pollinator() {
    let p = Player::P0;
    let mut g = scenario(p);
    g.state.players[p.index()].mana = [0; 6];
    g.state.players[p.index()].life = 8;
    g.state.turn = 15;
    let card = put(&mut g, p, "Nature's Rhythm", Zone::Hand);
    let [_, _, pollinator, _, _, _, _, swamp, _] = [
        "Blooming Marsh",
        "Forest",
        "Gene Pollinator",
        "Overgrown Tomb",
        "Starting Town",
        "Starting Town",
        "Stomping Ground",
        "Swamp",
        "Wastewood Verge",
    ]
    .map(|name| put(&mut g, p, name, Zone::Battlefield));
    for _ in 0..2 {
        spawn(&mut g, p, crate::treasure(), Zone::Battlefield);
    }
    // Every possible partner already makes one mana. X = 9 would need eleven.
    let (world, goal) = rhythm_funding(&g, card, 9);
    assert_eq!(world.total_mana_upper(), 10);
    assert!(!world.optimistic(&goal));

    let before = g.snapshot();
    TEST_FUNDING_EXPANSIONS.set(0);
    let start = std::time::Instant::now();
    let view = g.observe(p);
    let expanded = TEST_FUNDING_EXPANSIONS.get();
    eprintln!(
        "returned in {:?}, {} actions, {expanded} states expanded",
        start.elapsed(),
        view.actions.len()
    );
    // Two successful probes (X = 0 and 8) need 12 taps in all. Leave
    // room for a different search order without timing the test in CI.
    assert!(expanded <= 32, "expanded {expanded} funding states");
    assert_eq!(g.snapshot(), before);
    assert!(view.actions.contains(&Action::Pass));

    // A hidden replacement can put library cards in the funding inventory.
    // It cannot replace life there or let a hidden Safehouse borrow mana.
    let mut hidden = g.clone();
    for (seat, name) in [
        (p.other(), "Ashiok, Wicked Manipulator"),
        (p, "Mirran Safehouse"),
    ] {
        let top = hidden.top_library_card(seat).unwrap();
        hidden.state.objects[top as usize].card = rustmage::Card::from_name(name).unwrap();
        let (world, goal) = rhythm_funding(&hidden, card, 9);
        assert!(!world.optimistic(&goal), "hidden {name} disabled pruning");
        TEST_FUNDING_EXPANSIONS.set(0);
        assert_eq!(hidden.observe(p).actions, view.actions);
        assert!(TEST_FUNDING_EXPANSIONS.get() <= 32);
    }

    let cast = Action::AnnounceCast { card };
    let index = view.actions.iter().position(|a| *a == cast).unwrap();
    let mut indexed = g.clone();
    indexed.apply_index(p, view.revision, index).unwrap();
    act(&mut g, cast);
    assert_eq!(indexed.snapshot(), g.snapshot());
    let domain = g.observe(p).x_choice.unwrap();
    assert_eq!(
        domain.intervals,
        [XInterval {
            minimum: 0,
            maximum: 8
        }]
    );
    assert!(domain.alternating.is_empty());
    reject(&mut g, Action::ChooseX { value: 9 });
    act(&mut g, Action::ChooseX { value: 8 });

    // The Pollinator can still convert the Swamp's tap to green at the limit.
    act(
        &mut g,
        Action::AnnounceMana {
            card: pollinator,
            ability: 0,
            counter_payment: Default::default(),
            production: [0, 0, 0, 0, 1, 0],
        },
    );
    let object = g.object_ref(swamp);
    act(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    pay_with_exact_budget(&mut g, 10); // Seven lands, two Treasures, then pay.
    assert_eq!(g.object_view(card).zone, Zone::Stack);
    assert_eq!(g.state.stack.last().unwrap().x, Some(8));
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
}

#[test]
fn pollinator_capacity_matches_exhaustive_taps() {
    // These sources only tap or sacrifice. Walk their legal moves directly,
    // without the affordability search or its pruning.
    fn exhaustive(world: &FundingState<'_>, goal: &FundingGoal) -> u128 {
        let mut best = if world.mana[4] >= 2 {
            world.mana.iter().sum()
        } else {
            0
        };
        for step in world.moves(goal) {
            world.visit_applied(&step, &mut |next| {
                best = best.max(exhaustive(next, goal));
                false
            });
        }
        best
    }

    let p = Player::P1;
    for (partner, tapped) in [
        ("Grizzly Bears", false),
        ("Grizzly Bears", true),
        ("Gene Pollinator", false),
        ("Swamp", false),
        ("Scene of the Crime", false), // Can also tap alone for colorless.
        ("Gilded Lotus", false),
    ] {
        let mut g = scenario(p);
        g.state.players[p.index()].mana = [0; 6];
        let card = put(&mut g, p, "Nature's Rhythm", Zone::Hand);
        put(&mut g, p, "Forest", Zone::Battlefield);
        put(&mut g, p, "Gene Pollinator", Zone::Battlefield);
        spawn(&mut g, p, crate::treasure(), Zone::Battlefield);
        let other = put(&mut g, p, partner, Zone::Battlefield);
        g.state.objects[other as usize].tapped = tapped;
        let (world, goal) = rhythm_funding(&g, card, 0);
        let maximum = exhaustive(&world, &goal);
        assert_eq!(
            world.total_mana_upper(),
            maximum,
            "{partner}, tapped={tapped}"
        );
        act(&mut g, Action::AnnounceCast { card });
        assert_eq!(
            g.x_choice().unwrap().intervals,
            [XInterval {
                minimum: 0,
                maximum: u32::try_from(maximum - 2).unwrap(),
            }],
            "{partner}, tapped={tapped}"
        );
    }
}

fn announce_rhythm(g: &mut Game, x: u32) {
    let p = g.actor().unwrap();
    g.state.players[p.index()].mana = [0; 6];
    let card = put(g, p, "Nature's Rhythm", Zone::Hand);
    let (world, goal) = rhythm_funding(g, card, x);
    assert!(world.optimistic(&goal), "pruned a legal X = {x} payment");
    act(g, Action::AnnounceCast { card });
    act(g, Action::ChooseX { value: x });
}

#[test]
fn pollinator_preserves_a_discounted_non_tap_mana_ability() {
    let p = Player::P0;
    let mut g = scenario(p);
    let forest = put(&mut g, p, "Forest", Zone::Battlefield);
    let tezzeret = put(&mut g, p, "Tezzeret, Betrayer of Flesh", Zone::Battlefield);
    let worker = put(&mut g, p, "Salvaged Manaworker", Zone::Battlefield);
    for id in [tezzeret, worker] {
        g.state.objects[id as usize].tapped = true;
    }
    // Keep the exact search for the free activation both with the Pollinator
    // and when library cards are retained for potential life payments.
    let mut hidden = g.clone();
    put(
        &mut hidden,
        p.other(),
        "Ashiok, Wicked Manipulator",
        Zone::Library,
    );
    put(&mut hidden, p, "Mirran Safehouse", Zone::Library);
    put(&mut g, p, "Gene Pollinator", Zone::Battlefield);
    for mut g in [g, hidden] {
        announce_rhythm(&mut g, 0);
        act(
            &mut g,
            Action::ActivateMana {
                card: worker,
                ability: 0,
                payment: [0; 6],
                counter_payment: Default::default(),
                production: [0, 0, 0, 0, 1, 0],
            },
        );
        act(&mut g, Action::TapMana { card: forest });
        pay(&mut g);
        assert_eq!(g.state.stack.last().unwrap().x, Some(0));
    }
}

#[test]
fn pollinator_preserves_doubled_tap_triggers() {
    let p = Player::P1;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Lwaxana Troi, Charming Guest", Zone::Battlefield);
    let cub = put(&mut g, p, "Badgermole Cub", Zone::Battlefield);
    g.state.objects[cub as usize].tapped = true;
    act(
        &mut g,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Default::default(),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(cub),
        },
    );
    pay(&mut g);
    settle(&mut g);
    // Each Elf produces one green and triggers the Cub twice.
    let elves = [(); 2].map(|()| put(&mut g, p, "Llanowar Elves", Zone::Battlefield));
    put(&mut g, p, "Gene Pollinator", Zone::Battlefield);
    announce_rhythm(&mut g, 4);
    for card in elves {
        act(&mut g, Action::TapMana { card });
    }
    pay(&mut g);
    assert_eq!(g.state.stack.last().unwrap().x, Some(4));
}

#[test]
fn returned_pollinator_can_use_its_treasure_ability_without_a_partner() {
    let p = Player::P0;
    let mut g = scenario(p);
    g.state.players[p.index()].mana = [0; 6];
    let vraska = put(&mut g, p, "Vraska, the Silencer", Zone::Graveyard);
    let pollinator = put(&mut g, p.other(), "Gene Pollinator", Zone::Graveyard);
    let mut entry = g.entry_move(pollinator, Zone::Battlefield, true);
    entry.controller = p;
    entry.return_modification = Some((
        rustmage_core::cards::ReturnKind::Treasure,
        g.object_ref(vraska),
    ));
    g.stage_entries(vec![entry], None);
    g.advance_entries();
    g.state.objects[pollinator as usize].tapped = false;
    let card = put(&mut g, p, "Healer's Hawk", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card });
    let grantor = g.object_ref(pollinator);
    act(
        &mut g,
        Action::TapGrantedMana {
            card: pollinator,
            grantor,
            production: [1, 0, 0, 0, 0, 0],
        },
    );
    pay(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Stack);
    assert_eq!(g.object_view(pollinator).zone, Zone::Graveyard);
}

fn pay_with_exact_budget(game: &mut Game, steps: usize) {
    let actor = game.actor().unwrap();
    let view = game.observe(actor);
    let id = view.attempt.unwrap().attempt_id;
    let start = view.revision;
    let options = AutoTapOptions::default();
    let before = game.snapshot();
    let plan = game.plan_mana_payment(actor, start, id, &options).unwrap();
    assert_eq!(plan.status, AutoTapStatus::Completed);
    assert_eq!(plan.actions.len(), steps);
    for limit in [0, 1, steps - 1] {
        assert_eq!(
            game.auto_pay_mana_with_limit(actor, start, id, &options, limit),
            Err(Error::StepLimitExceeded)
        );
        assert_eq!(game.revision(), start);
        assert_eq!(game.snapshot(), before);
        assert_eq!(
            serde_json::to_value(game.observe(actor)).unwrap(),
            serde_json::to_value(&view).unwrap()
        );
    }
    let mut manual = game.clone();
    for action in &plan.actions {
        act(&mut manual, action.clone());
    }
    let result = game
        .auto_pay_mana_with_limit(actor, start, id, &options, steps)
        .unwrap();
    assert_eq!(result, plan);
    assert_eq!(game.snapshot(), manual.snapshot());
    assert_eq!(game.revision(), start + steps as u64);
    assert_eq!(
        game.auto_pay_mana_with_limit(actor, start, id, &options, steps),
        Err(Error::StaleRevision)
    );
    assert_eq!(game.snapshot(), manual.snapshot());
}

#[test]
fn gigantosaurus_needs_five_taps_and_one_payment_or_commits_nothing() {
    let p = Player::P0;
    let mut game = scenario(p);
    game.state.players[p.index()].mana = [0; 6];
    let forests = [(); 5].map(|()| put(&mut game, p, "Forest", Zone::Battlefield));
    let card = put(&mut game, p, "Gigantosaurus", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card });
    pay_with_exact_budget(&mut game, 6);
    assert!(forests.into_iter().all(|id| game.object_view(id).tapped));
    assert_eq!(game.object_view(card).zone, Zone::Stack);
    settle(&mut game);
    assert_eq!(stats(&game, card), (10, 10));
}

fn targeted_cast(game: &mut Game, card: CardId, target: CardId) {
    act(game, Action::AnnounceCast { card });
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    pay_with_exact_budget(game, 2);
}

#[test]
fn holding_the_plains_lets_shardmages_rescue_answer_stab() {
    let p = Player::P0;
    let mut root = scenario(p);
    for seat in &mut root.state.players {
        seat.mana = [0; 6];
    }
    let first = put(&mut root, p, "Savannah Lions", Zone::Battlefield);
    let second = put(&mut root, p, "Savannah Lions", Zone::Hand);
    let rescue = put(&mut root, p, "Shardmage's Rescue", Zone::Hand);
    let plains = put(&mut root, p, "Plains", Zone::Battlefield);
    let stab = put(&mut root, p.other(), "Stab", Zone::Hand);
    put(&mut root, p.other(), "Swamp", Zone::Battlefield);
    for hold in [true, false] {
        let mut game = root.clone();
        if !hold {
            act(&mut game, Action::AnnounceCast { card: second });
            pay_with_exact_budget(&mut game, 2);
            settle(&mut game);
        }
        assert_eq!(game.object_view(plains).tapped, !hold);
        act(&mut game, Action::Pass);
        targeted_cast(&mut game, stab, first);
        act(&mut game, Action::Pass);
        if hold {
            targeted_cast(&mut game, rescue, first);
        } else {
            reject(&mut game, Action::AnnounceCast { card: rescue });
        }
        settle(&mut game);
        assert_eq!(game.object_view(stab).zone, Zone::Graveyard);
        assert_eq!(game.on_battlefield(first), hold);
        assert_eq!(game.on_battlefield(second), !hold);
        assert_eq!(game.on_battlefield(rescue), hold);
    }
}
