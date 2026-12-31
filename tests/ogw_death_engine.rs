//! Last-known control and attachments, and exile with immediate token creation.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules},
        *,
    },
    engine::*,
};

const ZOMBIE: Card = Card::from_catalogue_id(5258);
const SCION: Card = Card::from_catalogue_id(15990);
const EXILE: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    extras: &CardExtras {
        zone_replacement: Some(
            ZoneReplacementRule::ExileOpposingNontokenCreatureDeathCreateToken(ZOMBIE),
        ),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const EQUIPPED: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule {
            subject: DepartureSubject::Equipped,
            ..DepartureRule::YOUR_CREATURE_DIES
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};

fn deaths(g: &Game, p: Player) -> u64 {
    g.observe(p.other()).players[p.index()].controlled_nontoken_creatures_died_this_turn
}

#[test]
fn count_deaths_by_last_controller_at_resolution_excluding_tokens_and_exile() {
    const COUNT: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::CreateTokens {
                players: PlayerSet::Controller,
                token: SCION,
                amount: AmountValue::Stat(StatValue::ControlledNontokenCreaturesDiedThisTurn),
                tapped: false,
            }],
        ),
        ..CardRules::EMPTY
    };
    let definition = Card::from_name("Divination").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &COUNT)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let stolen = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    g.state.objects[stolen as usize].controller = p;
    put(&mut g, p, "Bear Cub", Zone::Battlefield);
    put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let replaced = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    g.add_counter(replaced, CounterKind::Finality, 1);
    g.create_tokens(p, ZOMBIE, 1, false);
    let wrath = put(&mut g, p, "Day of Judgment", Zone::Hand);
    cast(&mut g, wrath, None);
    settle(&mut g);
    assert_eq!(g.object_view(replaced).zone, Zone::Exile);
    assert_eq!(
        g.observe(p).players[p.index()].controlled_creatures_died_this_turn,
        3
    );
    assert_eq!(deaths(&g, p), 2);
    assert_eq!(deaths(&g, p.other()), 1);

    let late = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let spell = spawn(&mut g, p, definition, Zone::Hand);
    cast(&mut g, spell, None);
    let before = g.snapshot();
    g.move_object(late, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.controlled_token_ids(p).count(), 3);
    g.restore(&before).unwrap();
    settle(&mut g);
    assert_eq!(g.controlled_token_ids(p).count(), 2);
    g.finish_cleanup();
    assert_eq!(deaths(&g, p), 0);
    assert_eq!(deaths(&g, p.other()), 0);
}

#[test]
fn equipped_deaths_include_self_and_tokens_once_even_if_equipment_also_leaves() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &EQUIPPED)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let aura_only = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let aura = put(&mut g, p, "Ethereal Armor", Zone::Battlefield);
    g.state.objects[aura as usize].attached_to = Some(g.object_ref(aura_only));
    g.create_tokens(p, ZOMBIE, 1, false);
    let token = g.controlled_token_ids(p).next().unwrap();
    let mut leaving = vec![source, token, enemy, aura_only, aura];
    for (controller, host) in [(p.other(), source), (p, token), (p, token), (p, enemy)] {
        let gear = put(&mut g, controller, "Short Bow", Zone::Battlefield);
        assert!(g.attach_equipment(g.object_ref(gear), g.object_ref(host)));
        leaving.push(gear);
    }
    let mut exile = g.clone();
    exile.move_object(token, Zone::Exile);
    assert!(exile.state.pending_triggers.is_empty());

    let before = g.death_trigger_sources();
    let batch = g.move_objects_raw(&leaving, Zone::Graveyard);
    g.finish_zone_events(&batch, &before);
    assert_eq!(g.state.pending_triggers.len(), 2);
    g.prepare_triggers();
    while let Some(action) = g
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::PutTrigger { .. }))
    {
        act(&mut g, action);
    }
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
}

#[test]
fn equipped_departure_observers_index_links_once_per_batch() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &EQUIPPED)]);
    let p = Player::P1;
    for width in [8, 32] {
        let mut g = scenario(p);
        put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let mut leaving = Vec::new();
        for _ in 0..width {
            let host = put(&mut g, p, "Bear Cub", Zone::Battlefield);
            let gear = put(&mut g, p, "Short Bow", Zone::Battlefield);
            assert!(g.attach_equipment(g.object_ref(gear), g.object_ref(host)));
            leaving.push(host);
        }
        let before = g.death_trigger_sources();
        Game::take_departure_observer_rows();
        let events = g.move_objects_raw(&leaving, Zone::Graveyard);
        g.finish_zone_events(&events, &before);
        let work = Game::take_departure_observer_rows();
        assert_eq!(g.state.pending_triggers.len(), width);
        assert!(
            (2 * width..=12 * width + 1).contains(&work),
            "{width} creatures examined {work} rows"
        );
    }
}

#[test]
fn exile_creates_immediately_for_last_controller_and_never_for_tokens() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &EXILE)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let provider = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    g.state.objects[provider as usize].controller = p;
    let victim = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    g.state.objects[victim as usize].controller = p.other();
    g.create_tokens(p.other(), ZOMBIE, 1, false);
    let token = g.controlled_token_ids(p.other()).next().unwrap();
    assert_eq!(
        g.move_object(token, Zone::Graveyard).destination,
        Zone::Graveyard
    );
    assert_eq!(g.controlled_token_ids(p).count(), 0);
    assert_eq!(
        g.move_object(victim, Zone::Graveyard).destination,
        Zone::Exile
    );
    let created = g.controlled_token_ids(p).next().unwrap();
    assert_eq!(g.object_view(created).card, ZOMBIE);
    assert!(!g.object_view(created).tapped);
    assert_eq!(deaths(&g, p.other()), 0);
    assert!(g.state.pending_triggers.is_empty());
    assert!(g.state.stack.is_empty());
    assert_eq!(
        g.move_object(provider, Zone::Graveyard).destination,
        Zone::Graveyard
    );
    assert_eq!(deaths(&g, p), 1);
}

#[test]
fn simultaneous_exile_choices_apply_only_the_selected_replacements_and_replay() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &EXILE)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let provider = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let first = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let second = put(&mut g, p.other(), "Savannah Lions", Zone::Battlefield);
    put(&mut g, p, "Rest in Peace", Zone::Battlefield);
    put(&mut g, p, "Doubling Season", Zone::Battlefield);
    let wrath = put(&mut g, p, "Day of Judgment", Zone::Hand);
    cast(&mut g, wrath, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);

    let pick = Action::ChooseZoneReplacement {
        effect: ZoneReplacementKind::ExileCreateToken {
            source: g.object_ref(provider),
        },
    };
    assert_eq!(
        serde_json::from_value::<Action>(serde_json::to_value(&pick).unwrap()).unwrap(),
        pick
    );
    assert!(g.observe(p).zone_replacement_choice.is_none());
    assert_eq!(g.apply(p, pick.clone()), Err(Error::WrongActor));
    let illegal = Action::ChooseZoneReplacement {
        effect: ZoneReplacementKind::ExileCreateToken {
            source: g.object_ref(first),
        },
    };
    reject(&mut g, illegal);
    let before = g.snapshot();
    let rev = g.revision();
    let index = g.legal_actions().iter().position(|a| a == &pick).unwrap();
    let mut indexed = g.clone();
    indexed.apply_index(p.other(), rev, index).unwrap();
    act(&mut g, pick.clone());
    assert_eq!(g.snapshot(), indexed.snapshot());
    assert_eq!(g.object_view(first).zone, Zone::Battlefield);
    assert_eq!(g.controlled_token_ids(p).count(), 0);
    drop(g);
    act(&mut indexed, pick.clone());
    settle(&mut indexed);
    for id in [first, second, provider] {
        assert_eq!(indexed.object_view(id).zone, Zone::Exile);
    }
    assert_eq!(indexed.controlled_token_ids(p).count(), 4);
    assert_eq!(deaths(&indexed, p.other()), 0);
    indexed.restore(&before).unwrap();
    assert_eq!(
        indexed.apply_index(p.other(), rev, index),
        Err(Error::StaleRevision)
    );
    act(
        &mut indexed,
        Action::ChooseZoneReplacement {
            effect: ZoneReplacementKind::Exile,
        },
    );
    act(&mut indexed, pick);
    settle(&mut indexed);
    assert_eq!(indexed.controlled_token_ids(p).count(), 2);
}

#[test]
fn sacrifice_for_mana_projects_actual_death_or_exile_and_commits_once() {
    use rustmage_core::engine::{
        ability_world::CharacteristicWorld,
        funding::{FundingGoal, FundingState},
    };
    const SACRIFICE: CardRules = CardRules {
        effect: Effect::Creature(1, 1),
        activated: &[ActivatedAbility::untargeted(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            &[Instruction::AddMana(ManaProduction::colorless(1))],
        )],
        ..CardRules::EMPTY
    };
    let definition = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &EXILE), (definition, &SACRIFICE)]);
    let p = Player::P0;
    let goal = FundingGoal {
        actor: p,
        required: [0, 0, 0, 0, 0, 1],
        generic: 0,
        reserve: None,
        source: None,
    };
    for (replaced, destination, count) in [(false, Zone::Graveyard, 1), (true, Zone::Exile, 0)] {
        let mut g = scenario(p);
        g.state.players[p.index()].mana = [0; 6];
        if replaced {
            put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
        }
        let source = spawn(&mut g, p, definition, Zone::Battlefield);
        let action = Action::ActivateMana {
            card: source,
            ability: 0,
            payment: [0; 6],
            counter_payment: Counters::default(),
            production: goal.required,
        };
        let before = g.snapshot();
        let world = FundingState::from_game(&g, &goal);
        let step = world
            .moves(&goal)
            .into_iter()
            .find(|step| world.action(step) == action)
            .unwrap();
        let mut outcomes = Vec::new();
        world.visit_applied(&step, &mut |next| {
            assert_eq!(
                next.projected_event_game()
                    .controlled_token_ids(p.other())
                    .count(),
                usize::from(replaced)
            );
            outcomes.push((
                next.object(source).zone,
                deaths(&next.projected_event_game(), p),
            ));
            false
        });
        assert_eq!(outcomes, [(destination, count)]);
        assert_eq!(g.snapshot(), before);
        act(&mut g, action);
        assert_eq!(g.object_view(source).zone, destination);
        assert_eq!(deaths(&g, p), count);
        assert_eq!(
            g.controlled_token_ids(p.other()).count(),
            usize::from(replaced)
        );
        assert_eq!(g.state.players[p.index()].mana, goal.required);
    }
}

#[test]
fn a_simultaneously_departing_token_doubler_applies_to_death_replacements() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &EXILE)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let provider = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let doubler = put(&mut g, p, "Mondrak, Glory Dominus", Zone::Battlefield);
    let victim = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let wrath = put(&mut g, p, "Day of Judgment", Zone::Hand);
    cast(&mut g, wrath, None);
    settle(&mut g);
    assert_eq!(g.object_view(provider).zone, Zone::Graveyard);
    assert_eq!(g.object_view(doubler).zone, Zone::Graveyard);
    assert_eq!(g.object_view(victim).zone, Zone::Exile);
    assert_eq!(g.controlled_token_ids(p).count(), 2);
}

#[test]
fn departed_token_doubler_still_has_its_exact_ordering_choice() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &EXILE)]);
    let p = Player::P1;
    let mut g = scenario(p);
    put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let doubler = put(&mut g, p, "Mondrak, Glory Dominus", Zone::Battlefield);
    let old = g.object_ref(doubler);
    put(&mut g, p, "Doubling Season", Zone::Battlefield);
    put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let wrath = put(&mut g, p, "Day of Judgment", Zone::Hand);
    cast(&mut g, wrath, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert_eq!(g.object_view(doubler).zone, Zone::Graveyard);
    let choose = |source| Action::ChooseReplacement { source, ability: 0 };
    let current = g.object_ref(doubler);
    reject(&mut g, choose(current));
    let index = g
        .legal_actions()
        .iter()
        .position(|a| *a == choose(old))
        .unwrap();
    let mut indexed = g.clone();
    indexed.apply_index(p, g.revision(), index).unwrap();
    act(&mut g, choose(old));
    assert_eq!(g.snapshot(), indexed.snapshot());
    settle(&mut g);
    assert_eq!(g.controlled_token_ids(p).count(), 4);
}

const ZOMBIES: StatValue = StatValue::Count(CountFilter {
    subtype: Some("Zombie"),
    ..CountFilter::battlefield(CastRelation::Opponent, CREATURE_KIND)
});
const COUNT_ZOMBIES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        &[Instruction::AddMana(ManaProduction::ChoiceStat {
            colors: 2,
            amount: &ZOMBIES,
        })],
    )],
    ..CardRules::EMPTY
};

#[test]
fn a_sacrifice_can_fund_a_spell_by_counting_the_new_opposing_zombie() {
    pay_with_zombie(false);
}

#[test]
fn ordering_entry_counters_during_a_mana_payment_preserves_funding_and_replay() {
    pay_with_zombie(true);
}

fn pay_with_zombie(ordered: bool) {
    use rustmage_core::engine::funding::{FundingGoal, FundingState};
    const BLUE: Mana = [0, 1, 0, 0, 0, 0];
    let definition = Card::from_name("Bear Cub").unwrap();
    let _rules =
        fixture_rules::activate(&[(Card::GrizzlyBears, &EXILE), (definition, &COUNT_ZOMBIES)]);
    let p = Player::P0;
    let mut g = scenario(p);
    g.state.players[p.index()].mana = [0; 6];
    let source = spawn(&mut g, p, definition, Zone::Battlefield);
    let spell = put(&mut g, p, "Opt", Zone::Hand);
    let cast = Action::AnnounceCast { card: spell };
    reject(&mut g, cast.clone());
    put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    if ordered {
        for provider in [
            "Renata, Called to the Hunt",
            "Winding Constrictor",
            "Conclave Mentor",
        ] {
            put(&mut g, p.other(), provider, Zone::Battlefield);
        }
    }
    let before = g.snapshot();
    let goal = FundingGoal {
        actor: p,
        required: BLUE,
        generic: 0,
        reserve: None,
        source: None,
    };
    let world = FundingState::from_game(&g, &goal);
    let step = world
        .moves(&goal)
        .into_iter()
        .find(|step| {
            matches!(
                world.action(step), Action::ActivateMana {card, ..} if card == source
            )
        })
        .unwrap();
    assert!(world.visit_applied(&step, &mut |paid| {
        assert_eq!(paid.mana, BLUE.map(u128::from));
        if ordered {
            let projected = paid.projected_event_game();
            let zombie = projected.controlled_token_ids(p.other()).next().unwrap();
            assert_eq!(projected.counter_count(zombie, CounterKind::PlusOne), 3);
        }
        paid.reachable(&goal)
    }));
    assert_eq!(g.snapshot(), before);
    choose(&mut g, |action| {
        matches!(action,
            Action::ActivateMana {card, ..} | Action::AnnounceMana {card, ..} if *card == source
        )
    });
    if g.object_view(source).zone == Zone::Battlefield {
        pay(&mut g);
    }
    if ordered {
        let choices = g
            .legal_actions()
            .into_iter()
            .filter(|a| matches!(a, Action::ChooseReplacement { .. }))
            .collect::<Vec<_>>();
        assert_eq!(choices.len(), 2);
        assert_eq!(g.actor(), Some(p.other()));
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        crate::iko::branch(&mut g, choices[1].clone());
        let zombie = g.controlled_token_ids(p.other()).next().unwrap();
        assert_eq!(g.counter_count(zombie, CounterKind::PlusOne), 3);
    }
    let choice = Action::ChooseMana { production: BLUE };
    if g.legal_actions().contains(&choice) {
        act(&mut g, choice);
    }
    assert_eq!(g.controlled_token_ids(p.other()).count(), 1);
    assert_eq!(g.state.players[p.index()].mana, BLUE);
    act(&mut g, cast);
    pay(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Stack);
}

#[test]
fn projected_token_batches_reuse_slots_apply_doublers_and_respect_competing_exile() {
    use rustmage_core::engine::{
        ability_world::CharacteristicWorld,
        funding::{FundingGoal, FundingState},
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &EXILE)]);
    let p = Player::P1;
    let mut g = scenario(p);
    g.create_tokens(p, ZOMBIE, 1, false);
    let old = g.controlled_token_ids(p).next().unwrap();
    g.move_object(old, Zone::Graveyard);
    g.state_based_actions();
    assert_eq!(g.object_view(old).zone, Zone::Outside);
    let first = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let second = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    put(&mut g, p.other(), "Doubling Season", Zone::Battlefield);
    let goal = FundingGoal {
        actor: p,
        required: [0; 6],
        generic: 0,
        reserve: None,
        source: None,
    };
    for competing in [false, true] {
        if competing {
            put(&mut g, p, "Rest in Peace", Zone::Battlefield);
        }
        let before = g.snapshot();
        let world = FundingState::from_game(&g, &goal);
        assert!(
            world.cost_departures(&[g.object_ref(first)], Zone::Graveyard, &mut |one| {
                let expected = if competing { 0 } else { 2 };
                assert_eq!(
                    one.projected_event_game()
                        .controlled_token_ids(p.other())
                        .count(),
                    expected
                );
                assert!(one.cost_departures(
                    &[g.object_ref(second)],
                    Zone::Graveyard,
                    &mut |both| {
                        let event = both.projected_event_game();
                        assert_eq!(event.controlled_token_ids(p.other()).count(), 2 * expected);
                        for id in event.controlled_token_ids(p.other()) {
                            assert_eq!(both.object(id).card, ZOMBIE);
                        }
                        true
                    }
                ));
                true
            })
        );
        assert_eq!(g.snapshot(), before);
    }
}

#[test]
fn competing_exile_and_token_replacements_finish_before_sacrifice_mana() {
    let definition = Card::from_name("Bear Cub").unwrap();
    let _rules =
        fixture_rules::activate(&[(Card::GrizzlyBears, &EXILE), (definition, &COUNT_ZOMBIES)]);
    let p = Player::P0;
    let mut prefix = scenario(p);
    prefix.state.players[p.index()].mana = [0; 6];
    let source = spawn(&mut prefix, p, definition, Zone::Battlefield);
    let provider = put(&mut prefix, p.other(), "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut prefix, p, "Opt", Zone::Hand);
    put(&mut prefix, p, "Rest in Peace", Zone::Battlefield);
    for expected in [0, 1, 2, 4] {
        let mut g = prefix.clone();
        let season =
            (expected >= 2).then(|| put(&mut g, p.other(), "Doubling Season", Zone::Battlefield));
        if expected == 4 {
            put(
                &mut g,
                p.other(),
                "Mondrak, Glory Dominus",
                Zone::Battlefield,
            );
        }
        act(
            &mut g,
            Action::ActivateMana {
                card: source,
                ability: 0,
                payment: [0; 6],
                counter_payment: Counters::default(),
                production: [0; 6],
            },
        );
        let effect = if expected == 0 {
            ZoneReplacementKind::Exile
        } else {
            ZoneReplacementKind::ExileCreateToken {
                source: g.object_ref(provider),
            }
        };
        act(&mut g, Action::ChooseZoneReplacement { effect });
        if expected == 4 {
            let source = g.object_ref(season.unwrap());
            act(&mut g, Action::ChooseReplacement { source, ability: 0 });
        }
        assert_eq!(g.object_view(source).zone, Zone::Exile);
        assert_eq!(g.controlled_token_ids(p.other()).count(), expected);
        let mana = [0, expected as u32, 0, 0, 0, 0];
        let choose_mana = Action::ChooseMana { production: mana };
        if g.legal_actions().contains(&choose_mana) {
            act(&mut g, choose_mana);
        }
        assert_eq!(g.state.players[p.index()].mana, mana, "{expected} Zombies");
        let cast = Action::AnnounceCast { card: spell };
        if expected == 0 {
            reject(&mut g, cast);
        } else {
            act(&mut g, cast);
            pay(&mut g);
            assert_eq!(g.object_view(spell).zone, Zone::Stack);
        }
    }
}

#[test]
fn sacrifice_spell_resumes_after_token_order_without_repaying_its_costs() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &EXILE)]);
    let p = Player::P0;
    let mut g = scenario(p);
    g.state.players[p.index()].mana = [0, 0, 1, 0, 0, 0];
    put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let doubler = put(
        &mut g,
        p.other(),
        "Mondrak, Glory Dominus",
        Zone::Battlefield,
    );
    put(&mut g, p.other(), "Doubling Season", Zone::Battlefield);
    let sacrifice = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, p, "Corrupted Conviction", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    let object = g.object_ref(sacrifice);
    act(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    assert!(g.state.announcing.is_some());
    assert_eq!(g.object_view(sacrifice).zone, Zone::Exile);
    assert_eq!(g.controlled_token_ids(p.other()).count(), 0);
    let source = g.object_ref(doubler);
    act(&mut g, Action::ChooseReplacement { source, ability: 0 });
    assert!(g.state.announcing.is_none());
    assert_eq!(g.controlled_token_ids(p.other()).count(), 4);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert_eq!(g.object_view(spell).zone, Zone::Stack);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
}

#[test]
fn a_departing_thalia_taps_the_zombie_that_replaces_her_own_death() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &EXILE)]);
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let victim = put(
        &mut g,
        p.other(),
        "Thalia, Heretic Cathar",
        Zone::Battlefield,
    );
    let removal = put(&mut g, p, "Murder", Zone::Hand);
    cast(&mut g, removal, Some(Target::Card(victim)));
    settle(&mut g);
    assert_eq!(g.object_view(victim).zone, Zone::Exile);
    let zombie = g.controlled_token_ids(p).next().unwrap();
    assert!(g.object_view(zombie).tapped);
}

#[test]
fn simultaneous_departure_preserves_entry_counters_without_double_counting_survivors() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &EXILE)]);
    let p = Player::P1;
    for all in [false, true] {
        let mut g = scenario(p);
        put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let renata = put(&mut g, p, "Renata, Called to the Hunt", Zone::Battlefield);
        let victim = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        let spell = put(
            &mut g,
            p,
            if all { "Day of Judgment" } else { "Murder" },
            Zone::Hand,
        );
        cast(&mut g, spell, (!all).then_some(Target::Card(victim)));
        settle(&mut g);
        assert_eq!(g.on_battlefield(renata), !all);
        let zombie = g.controlled_token_ids(p).next().unwrap();
        assert_eq!(
            g.counter_count(zombie, CounterKind::PlusOne),
            1,
            "wrath={all}"
        );
        assert_eq!(stats(&g, zombie), (3, 3));
    }
}

#[test]
fn replacement_tokens_use_departing_entry_rules_in_payments_and_after_control_changes() {
    use rustmage_core::engine::funding::{FundingGoal, FundingState};
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &EXILE)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        put(&mut g, p, "Renata, Called to the Hunt", Zone::Battlefield);
        put(&mut g, p, "Winding Constrictor", Zone::Battlefield);
        let victim = put(&mut g, p, "Thalia, Heretic Cathar", Zone::Battlefield);
        g.state.objects[victim as usize].controller = p.other();
        let spell = put(&mut g, p, "Day of Judgment", Zone::Hand);
        let before = g.snapshot();
        let world = FundingState::from_game(
            &g,
            &FundingGoal {
                actor: p.other(),
                required: [0; 6],
                generic: 0,
                reserve: None,
                source: None,
            },
        );
        let check = |game: &Game| {
            let zombie = game.controlled_token_ids(p).next().unwrap();
            assert!(game.object_view(zombie).tapped);
            assert_eq!(game.counter_count(zombie, CounterKind::PlusOne), 2);
            assert_eq!(game.object_view(victim).zone, Zone::Exile);
        };
        assert!(
            world.cost_departures(&[g.object_ref(victim)], Zone::Graveyard, &mut |next| {
                check(&next.projected_event_game());
                true
            })
        );
        assert_eq!(g.snapshot(), before);
        cast(&mut g, spell, None);
        settle(&mut g);
        check(&g);
    }
}

#[test]
fn tapped_and_untapped_entry_replacements_keep_departed_source_identities() {
    const UNTAP: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::ControlledEntryUntapped(
                CREATURE_KIND,
            )],
        }],
        ..EXILE
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &UNTAP)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let provider = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let thalia = put(
        &mut g,
        p.other(),
        "Thalia, Heretic Cathar",
        Zone::Battlefield,
    );
    let untap = g.object_ref(provider);
    let tap = g.object_ref(thalia);
    use rustmage_core::engine::funding::{FundingGoal, FundingState};
    let before = g.snapshot();
    let payment = FundingState::from_game(
        &g,
        &FundingGoal {
            actor: p.other(),
            required: [0; 6],
            generic: 0,
            reserve: None,
            source: None,
        },
    );
    assert!(
        payment.cost_departures(&[tap], Zone::Graveyard, &mut |branch| {
            let world = branch.projected_event_game();
            let zombie = world.controlled_token_ids(p).next().unwrap();
            assert_eq!(world.object_view(thalia).zone, Zone::Exile);
            assert!(world.object_view(zombie).tapped);
            true
        })
    );
    assert_eq!(g.snapshot(), before);
    let spell = put(&mut g, p, "Day of Judgment", Zone::Hand);
    cast(&mut g, spell, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let choice = |source| Action::ChooseEntryReplacement {
        source,
        intrinsic: false,
    };
    let stale = choice(g.object_ref(thalia));
    reject(&mut g, stale);
    let checkpoint = g.snapshot();
    for (source, tapped) in [(tap, false), (untap, true)] {
        let index = g
            .legal_actions()
            .iter()
            .position(|a| *a == choice(source))
            .unwrap();
        let mut indexed = g.clone();
        indexed.apply_index(p, g.revision(), index).unwrap();
        act(&mut g, choice(source));
        assert_eq!(g.snapshot(), indexed.snapshot());
        settle(&mut g);
        let zombie = g.controlled_token_ids(p).next().unwrap();
        assert_eq!(g.object_view(zombie).tapped, tapped);
        g.restore(&checkpoint).unwrap();
    }
}

#[test]
fn token_entry_checks_see_predeparture_type_and_subtype_grants() {
    use rustmage_core::engine::funding::{FundingGoal, FundingState};
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &EXILE)]);
    let p = Player::P1;
    for source in [
        "Ygra, Eater of All",
        "Encroaching Mycosynth",
        "Maskwood Nexus",
    ] {
        let artifacts = source != "Maskwood Nexus";
        let mut g = scenario(p);
        put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let type_source = put(&mut g, p, source, Zone::Battlefield);
        if !artifacts {
            let arlinn = put(&mut g, p, "Arlinn, Voice of the Pack", Zone::Battlefield);
            g.add_counter(arlinn, CounterKind::Loyalty, 7);
        }
        let victim = put(
            &mut g,
            p.other(),
            if artifacts {
                "Manglehorn"
            } else {
                "Hill Giant"
            },
            Zone::Battlefield,
        );
        let spell = put(&mut g, p, "Planar Cleansing", Zone::Hand);
        let check = |game: &Game| {
            let zombie = game.controlled_token_ids(p).next().unwrap();
            let view = game.object_view(zombie);
            assert_eq!(view.kinds & ARTIFACT_KIND, 0);
            assert!(!view.has_subtype("Wolf"));
            assert_eq!(view.tapped, artifacts);
            assert_eq!(
                game.counter_count(zombie, CounterKind::PlusOne),
                u64::from(!artifacts)
            );
        };
        let projected = g.clone();
        let world = FundingState::from_game(
            &projected,
            &FundingGoal {
                actor: p.other(),
                required: [0; 6],
                generic: 0,
                reserve: None,
                source: None,
            },
        );
        let group = [
            projected.object_ref(type_source),
            projected.object_ref(victim),
        ];
        cast(&mut g, spell, None);
        settle(&mut g);
        check(&g);
        assert!(world.cost_departures(&group, Zone::Graveyard, &mut |next| {
            check(&next.projected_event_game());
            true
        }));
        assert_eq!(projected.controlled_token_ids(p).count(), 0);
    }
}

#[test]
fn a_disabled_provider_cannot_grant_counters_as_its_aura_leaves() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &EXILE)]);
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let renata = put(&mut g, p, "Renata, Called to the Hunt", Zone::Battlefield);
    put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let aura = put(&mut g, p, "Witness Protection", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(renata)));
    settle(&mut g);
    g.grant_keyword_effects(&[renata], g.object_ref(renata), Keywords::INDESTRUCTIBLE);
    let spell = put(&mut g, p, "Planar Cleansing", Zone::Hand);
    cast(&mut g, spell, None);
    settle(&mut g);
    assert!(g.on_battlefield(renata));
    assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
    let zombie = g.controlled_token_ids(p).next().unwrap();
    assert_eq!(g.counter_count(zombie, CounterKind::PlusOne), 0);
}

#[test]
fn payment_projection_can_choose_a_defender_for_an_attacking_replacement_token() {
    use rustmage_core::engine::ability_world::CharacteristicWorld;
    use rustmage_core::engine::funding::{FundingGoal, FundingState};
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &EXILE)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let attacker = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    put(&mut g, p, "Kira Nerys, Firebrand", Zone::Battlefield);
    let victim = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, p, "Murder", Zone::Hand);
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: attacker });
    act(&mut g, Action::FinishAttackers);
    let walker = put(
        &mut g,
        p.other(),
        "Kaito, Cunning Infiltrator",
        Zone::Battlefield,
    );
    g.add_counter(walker, CounterKind::Loyalty, 3);
    let before = g.snapshot();
    let world = FundingState::from_game(
        &g,
        &FundingGoal {
            actor: p.other(),
            required: [0; 6],
            generic: 0,
            reserve: None,
            source: None,
        },
    );
    let check = |game: &Game, target| {
        let zombie = game.controlled_token_ids(p).next().unwrap();
        assert!(game.object_view(zombie).tapped);
        let attack = game
            .state
            .attackers
            .iter()
            .find(|a| a.card == zombie)
            .unwrap();
        assert_eq!(attack.defender, Some(target));
    };
    let opponent = CombatDefender::Player(p.other());
    assert!(
        world.cost_departures(&[g.object_ref(victim)], Zone::Graveyard, &mut |next| {
            let projected = next.projected_event_game();
            check(&projected, opponent);
            let zombie = projected.controlled_token_ids(p).next().unwrap();
            assert!(CharacteristicWorld::attacking(next, zombie));
            assert!(next.unblocked[zombie as usize]);
            true
        })
    );
    assert_eq!(g.snapshot(), before);
    cast(&mut g, spell, Some(Target::Card(victim)));
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    for defender in [opponent, CombatDefender::Planeswalker(g.object_ref(walker))] {
        let mut branch = g.clone();
        act(
            &mut branch,
            Action::ChooseEntryAttackingDefender { defender },
        );
        check(&branch, defender);
    }
}

#[test]
fn recycled_token_slots_are_visible_to_the_next_payment_step() {
    use rustmage_core::engine::{
        ability_world::CharacteristicWorld,
        funding::{FundingGoal, FundingState},
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &EXILE)]);
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let victim = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let slot = spawn(&mut g, p.other(), SCION, Zone::Graveyard);
    g.cease_token(slot);
    let before = g.snapshot();
    let world = FundingState::from_game(
        &g,
        &FundingGoal {
            actor: p.other(),
            required: [0; 6],
            generic: 0,
            reserve: None,
            source: None,
        },
    );
    assert!(
        world.cost_departures(&[g.object_ref(victim)], Zone::Graveyard, &mut |next| {
            let projected = next.projected_event_game();
            assert_eq!(projected.controlled_token_ids(p).next(), Some(slot));
            let zombie = CharacteristicWorld::object(next, slot);
            assert_eq!(
                (zombie.card, zombie.zone, zombie.controller),
                (ZOMBIE, Zone::Battlefield, p)
            );
            assert!(!CharacteristicWorld::attacking(next, slot));
            assert_eq!(next.controlled_permanents[p.index()], 2);
            true
        })
    );
    assert_eq!(g.snapshot(), before);
}

#[test]
fn payment_projection_can_choose_haste_for_a_replacement_zombie_with_riot() {
    use rustmage_core::engine::funding::{FundingGoal, FundingState};
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &EXILE)]);
    let p = Player::P1;
    let mut g = scenario(p);
    put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    put(&mut g, p, "Maskwood Nexus", Zone::Battlefield);
    put(&mut g, p, "Spider-Punk", Zone::Battlefield);
    let victim = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let before = g.snapshot();
    let world = FundingState::from_game(
        &g,
        &FundingGoal {
            actor: p.other(),
            required: [0; 6],
            generic: 0,
            reserve: None,
            source: None,
        },
    );
    assert!(
        world.cost_departures(&[g.object_ref(victim)], Zone::Graveyard, &mut |next| {
            let game = next.projected_event_game();
            let zombie = game.controlled_token_ids(p).next().unwrap();
            assert!(game.object_view(zombie).keywords.contains(Keywords::HASTE));
            assert_eq!(game.counter_count(zombie, CounterKind::PlusOne), 0);
            assert_eq!(game.object_view(victim).zone, Zone::Exile);
            true
        })
    );
    assert_eq!(g.snapshot(), before);
}

#[test]
fn simultaneous_human_and_spider_types_block_grumgully_and_grant_riot_once() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &EXILE)]);
    let p = Player::P0;
    for survives in [false, true] {
        let mut g = scenario(p);
        put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        put(&mut g, p, "Grumgully, the Generous", Zone::Battlefield);
        let nexus = put(&mut g, p, "Maskwood Nexus", Zone::Battlefield);
        let spider = put(&mut g, p, "Spider-Punk", Zone::Battlefield);
        let victim = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        let spell = put(
            &mut g,
            p,
            if survives {
                "Murder"
            } else {
                "Planar Cleansing"
            },
            Zone::Hand,
        );
        cast(&mut g, spell, survives.then_some(Target::Card(victim)));
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        assert_eq!(g.on_battlefield(nexus), survives);
        assert_eq!(g.on_battlefield(spider), survives);
        for counter in [false, true] {
            let mut branch = g.clone();
            act(&mut branch, Action::ChooseEntryRiot { counter });
            assert!(!matches!(branch.state.pending, Pending::EntryRiot { .. }));
            settle(&mut branch);
            let zombie = branch.controlled_token_ids(p).next().unwrap();
            let view = branch.object_view(zombie);
            assert_eq!(view.has_subtype("Human"), survives);
            assert_eq!(view.keywords.contains(Keywords::HASTE), !counter);
            assert_eq!(
                branch.counter_count(zombie, CounterKind::PlusOne),
                u64::from(counter)
            );
        }
    }
}

#[test]
fn a_departing_artifact_grant_applies_to_a_counter_replacement_filter() {
    const DOUBLE: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(
                0,
                ReplacementSpec::ControlledArtifactCountersPlaced {
                    kind: CounterKind::PlusOne,
                    factor: 2,
                },
            )],
        }],
        ..EXILE
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &DOUBLE)]);
    let p = Player::P1;
    let mut g = scenario(p);
    put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    put(&mut g, p, "Renata, Called to the Hunt", Zone::Battlefield);
    put(&mut g, p, "Encroaching Mycosynth", Zone::Battlefield);
    put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, p, "Planar Cleansing", Zone::Hand);
    cast(&mut g, spell, None);
    settle(&mut g);
    let zombie = g.controlled_token_ids(p).next().unwrap();
    assert_eq!(g.object_view(zombie).kinds & ARTIFACT_KIND, 0);
    assert_eq!(g.counter_count(zombie, CounterKind::PlusOne), 2);
}

#[test]
fn a_wide_replacement_token_group_reuses_one_prepared_view() {
    let p = Player::P1;
    for width in [12, 48] {
        let mut g = scenario(p);
        for _ in 0..width {
            put(&mut g, p, "Renata, Called to the Hunt", Zone::Battlefield);
            put(
                &mut g,
                p.other(),
                "Thalia, Heretic Cathar",
                Zone::Battlefield,
            );
        }
        let frozen = g.freeze_token_sources();
        let moves = g.allocate_copy_group_entries(
            p,
            &[TokenGroupView {
                token: ZOMBIE,
                amount: width as u128,
                tapped: false,
            }],
            &[None],
        );
        let mut group = death_entries::Group::default();
        let first = group.get(&g, &frozen.entries, &moves[0]);
        assert!(first.tapped);
        assert_eq!(first.bonuses[&CounterKind::PlusOne], width as u64);
        Game::limit_next_legality_check(2 * width);
        assert_eq!(
            g.check_work(|| moves[1..].iter().all(|m| {
                let effects = group.get(&g, &frozen.entries, m);
                effects.tapped && effects.bonuses[&CounterKind::PlusOne] == width as u64
            })),
            Some(true)
        );
    }
}
