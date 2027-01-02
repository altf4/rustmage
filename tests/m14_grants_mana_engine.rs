//! Shared mana grants and mana-production events.
use crate::{forks::branch, passes, support::*};
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const MANA_GRANT: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::tap_mana(
            ManaRecipients::ControlledKindAndSubtype {
                kinds: CREATURE_KIND,
                subtype: "Goblin",
            },
            ManaProduction::any_color(1),
        )],
    }],
    ..CardRules::EMPTY
};

const WATCHER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::NonbasicLandTappedForMana,
        &[Instruction::damage_players(PlayerSet::EventPlayer, 1)],
    )],
    ..CardRules::EMPTY
};
const BLUE: Mana = [0, 1, 0, 0, 0, 0];
const INSTANT: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::gain_life(2)]),
    ..CardRules::EMPTY
};

#[test]
fn nonbasic_taps_trigger_on_the_activating_player_above_or_below_the_instant() {
    let watcher = Card::from_name("Glorious Anthem").unwrap();
    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(watcher, &WATCHER), (spell, &INSTANT)]);
    for p in [Player::P0, Player::P1] {
        for controller in [p, p.other()] {
            let mut g = scenario(p);
            g.state.players[p.index()].mana = [0; 6];
            let provider = spawn(&mut g, controller, watcher, Zone::Battlefield);
            let land = put(&mut g, p, "Watery Grave", Zone::Battlefield);
            let card = spawn(&mut g, p, spell, Zone::Hand);
            let tap = Action::TapMana { card: land };
            let check = |game: &Game, index: usize| {
                for viewer in [p, p.other()] {
                    let observation = game.observe(viewer);
                    let item = &observation.stack[index];
                    assert!(matches!(item.kind, StackKind::TriggeredAbility { .. }));
                    assert_eq!(item.controller, controller);
                    assert_eq!(item.source.unwrap().object, game.object_ref(provider));
                    assert_eq!(item.event_player, Some(p));
                    assert_eq!(
                        item.event_object.as_ref().unwrap().object,
                        game.object_ref(land)
                    );
                    assert!(item.targets.is_empty());
                }
            };
            let mut floating = g.clone();
            branch(&mut floating, tap.clone());
            check(&floating, 0);
            reject(&mut floating, tap.clone());
            cast(&mut floating, card, None);
            assert_eq!(floating.state.stack.len(), 2);
            passes(&mut floating);
            assert_eq!(floating.state.players[p.index()].life, 22);
            settle(&mut floating);
            assert_eq!(floating.state.players[p.index()].life, 21);

            branch(&mut g, Action::AnnounceCast { card });
            assert!(g.state.pending_triggers.is_empty());
            let mut paying = g.clone();
            branch(&mut paying, tap.clone());
            assert!(paying.state.stack.is_empty());
            assert_eq!(paying.state.pending_triggers.len(), 1);
            assert_eq!(paying.state.players[p.index()].life, 20);
            assert!(paying.observe(p.other()).actions.is_empty());
            branch(&mut paying, Action::PayCosts { payment: BLUE });
            verify_payment(&mut g, tap);
            assert_eq!(g.snapshot(), paying.snapshot());
            assert_eq!(g.state.stack.len(), 2);
            check(&g, 1);
            g.move_object(provider, Zone::Exile);
            passes(&mut g);
            assert_eq!(g.state.players[p.index()].life, 19);
            settle(&mut g);
            assert_eq!(g.state.players[p.index()].life, 21);
            assert_eq!(g.state.players[p.other().index()].life, 20);
        }
    }
}

#[test]
fn each_tap_queues_separately_above_the_activated_ability_it_paid_for() {
    const LIFE: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        activated: &[ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(2, &[])),
            &[Instruction::gain_life(3)],
        )],
        ..CardRules::EMPTY
    };
    let watcher = Card::from_name("Glorious Anthem").unwrap();
    let _rules = fixture_rules::activate(&[(watcher, &WATCHER), (Card::GrizzlyBears, &LIFE)]);
    let p = Player::P0;
    let mut g = scenario(p);
    g.state.players[p.index()].mana = [0; 6];
    spawn(&mut g, p.other(), watcher, Zone::Battlefield);
    let source = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    let first = put(&mut g, p, "Watery Grave", Zone::Battlefield);
    let second = put(&mut g, p, "Steam Vents", Zone::Battlefield);
    branch(
        &mut g,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    for card in [first, second] {
        branch(&mut g, Action::TapMana { card });
    }
    assert!(g.state.stack.is_empty());
    assert_eq!(g.state.pending_triggers.len(), 2);
    pay(&mut g);
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        assert_eq!(g.actor(), Some(p.other()));
        choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    assert_eq!(g.state.stack.len(), 3);
    assert!(matches!(
        g.state.stack[0].kind,
        StackKind::ActivatedAbility { .. }
    ));
    for expected in [19, 18, 21] {
        passes(&mut g);
        assert_eq!(g.state.players[p.index()].life, expected);
    }
}

#[test]
fn retained_mana_restores_one_packet_and_undoing_it_restores_none() {
    let watcher = Card::from_name("Glorious Anthem").unwrap();
    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(watcher, &WATCHER), (spell, &INSTANT)]);
    let p = Player::P1;
    let mut g = scenario(p);
    g.state.players[p.index()].mana = [0; 6];
    spawn(&mut g, p.other(), watcher, Zone::Battlefield);
    let land = put(&mut g, p, "Watery Grave", Zone::Battlefield);
    let card = spawn(&mut g, p, spell, Zone::Hand);
    g.state.cast_rollback = Some(Box::new(cast_rollback::CastRollback::new(
        g.state.clone(),
        p,
        card,
    )));
    act(&mut g, Action::AnnounceCast { card });
    act(&mut g, Action::TapMana { card: land });
    assert_eq!(g.state.pending_triggers.len(), 1);
    g.finish_cast_rollback(false);
    for keep in [false, true] {
        let mut child = g.clone();
        branch(&mut child, Action::ChooseManaRollback { keep });
        assert_eq!(child.object_view(card).zone, Zone::Hand);
        assert_eq!(child.object_view(land).tapped, keep);
        assert_eq!(child.state.stack.len(), usize::from(keep));
        assert_eq!(
            child.state.players[p.index()].mana,
            if keep { BLUE } else { [0; 6] }
        );
        settle(&mut child);
        assert_eq!(
            child.state.players[p.index()].life,
            if keep { 19 } else { 20 }
        );
    }
}

#[test]
fn land_tap_damage_requires_actual_primary_mana_and_keeps_the_departing_land() {
    const LAND: CardRules = CardRules {
        effect: Effect::Land,
        activated: &[
            ActivatedAbility::untargeted(
                ActivationCost::TAP.with_self_sacrifice(),
                &[Instruction::AddMana(ManaProduction::Fixed([
                    0, 2, 0, 0, 0, 0,
                ]))],
            ),
            ActivatedAbility::untargeted(
                ActivationCost::TAP,
                &[Instruction::AddMana(ManaProduction::Fixed([0; 6]))],
            ),
            ActivatedAbility::untargeted(
                ActivationCost::ZERO.with_self_sacrifice(),
                &[Instruction::AddMana(ManaProduction::Fixed(BLUE))],
            ),
        ],
        ..CardRules::EMPTY
    };
    const BONUS: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::LandTapManaBonus(1)],
        }],
        ..CardRules::EMPTY
    };
    let watcher = Card::from_name("Glorious Anthem").unwrap();
    let producer = Card::from_name("Evolving Wilds").unwrap();
    let bonus = Card::from_name("Short Bow").unwrap();
    let _rules =
        fixture_rules::activate(&[(watcher, &WATCHER), (producer, &LAND), (bonus, &BONUS)]);
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    let source = spawn(&mut g, q, watcher, Zone::Battlefield);
    put(&mut g, p, "Leyline of Sanctity", Zone::Battlefield);
    spawn(&mut g, p, bonus, Zone::Battlefield);
    let basic = put(&mut g, p, "Island", Zone::Battlefield);
    let nonbasic = put(&mut g, p, "Watery Grave", Zone::Battlefield);
    let land = spawn(&mut g, q, producer, Zone::Battlefield);
    g.state.objects[land as usize].controller = p;
    branch(&mut g, Action::TapMana { card: basic });
    assert!(g.state.stack.is_empty());
    let mut ordinary = g.clone();
    ordinary.tap_objects_as(p, &[nonbasic]);
    assert!(ordinary.state.pending_triggers.is_empty());
    let extra = Action::TapGrantedMana {
        card: nonbasic,
        grantor: g.object_ref(nonbasic),
        production: [0, 0, 1, 0, 0, 0],
    };
    let mut granted = g.clone();
    branch(&mut granted, extra.clone());
    assert_eq!(granted.state.stack.len(), 1);
    settle(&mut granted);
    assert_eq!(granted.state.players[p.index()].life, 19);
    let mut blank = g.clone();
    let observer = blank.object_ref(source);
    blank.remove_abilities_exact(&[observer], observer, q, AnimationDuration::Permanent);
    act(&mut blank, extra);
    assert!(blank.state.stack.is_empty());

    g.state.players[p.index()].mana = [0; 6];
    let activate = |ability, production| Action::ActivateMana {
        card: land,
        ability,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production,
    };
    for (ability, output) in [(1, [0; 6]), (2, BLUE)] {
        let mut other = g.clone();
        branch(&mut other, activate(ability, output));
        assert_eq!(other.state.players[p.index()].mana, output);
        assert!(other.state.stack.is_empty());
    }
    let before = g.object_ref(land);
    branch(&mut g, activate(0, [0, 2, 0, 0, 0, 0]));
    assert_eq!(g.object_view(land).zone, Zone::Graveyard);
    assert_eq!(g.state.players[p.index()].mana, [0, 3, 0, 0, 0, 0]);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(
        g.state.stack[0].event_object.as_ref().unwrap().object,
        before
    );
    assert_eq!(g.state.stack[0].event_player, Some(p));
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 19);
    assert_eq!(g.state.players[q.index()].life, 20);
}

#[test]
fn katilda_and_lotus_ring_keep_attachment_first_in_queries_and_the_menu() {
    let p = Player::P0;
    let mut g = scenario(p);
    let katilda = put(&mut g, p, "Katilda, Dawnhart Prime", Zone::Battlefield);
    let human = put(&mut g, p, "Glory Seeker", Zone::Battlefield);
    let ring = put(&mut g, p, "Lotus Ring", Zone::Battlefield);
    assert!(g.attach_equipment(g.object_ref(ring), g.object_ref(human)));
    g.state.players[0].mana = [0; 6];
    let mut menu = g
        .legal_actions()
        .into_iter()
        .filter_map(|action| match action {
            Action::TapGrantedMana { card, grantor, .. } if card == human => Some(grantor),
            _ => None,
        })
        .collect::<Vec<_>>();
    menu.dedup();
    assert_eq!(menu, [g.object_ref(ring), g.object_ref(katilda)]);
    let query = || g.characteristic_query().mana_grants(human);
    let visited = ability_evaluation::during_visit(&g, query);
    assert_eq!(
        visited.iter().map(|row| row.source).collect::<Vec<_>>(),
        menu
    );
    assert!(visited[0].sacrifice && !visited[1].sacrifice);
    assert_eq!(query(), visited);
    for (source, amount) in [(ring, 3), (katilda, 1)] {
        let mut line = g.clone();
        let production = [amount, 0, 0, 0, 0, 0];
        branch(
            &mut line,
            Action::TapGrantedMana {
                card: human,
                grantor: g.object_ref(source),
                production,
            },
        );
        assert_eq!(line.state.players[0].mana, production);
        assert_eq!(line.on_battlefield(human), source == katilda);
    }
}

#[test]
fn subtype_mana_keeps_registry_order_across_multiple_types_and_shared_providers() {
    const SHARED: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::tap_mana(
                ManaRecipients::Controlled(CREATURE_KIND),
                ManaProduction::Fixed([0, 0, 0, 0, 0, 1]),
            )],
        }],
        ..MANA_GRANT
    };
    let human = Card::from_name("Katilda, Dawnhart Prime").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &MANA_GRANT),
        (Card::GrizzlyBears, &SHARED),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let one = spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
    let two = spawn(&mut g, p, human, Zone::Battlefield);
    let three = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    let four = spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
    let changeling = put(&mut g, p, "Universal Automaton", Zone::Battlefield);
    let noncreature = put(&mut g, p, "Boggart Mischief", Zone::Battlefield);
    let providers = |game: &Game, id| {
        game.characteristic_query()
            .mana_grants(id)
            .iter()
            .map(|m| m.source.card)
            .collect::<Vec<_>>()
    };
    assert_eq!(providers(&g, changeling), [one, two, three, four]);
    assert!(providers(&g, noncreature).is_empty());
    g.state.objects[two as usize].controller = p.other();
    assert_eq!(providers(&g, changeling), [one, three, four]);
    let target = g.object_ref(changeling);
    g.remove_abilities_exact(&[target], target, p, AnimationDuration::Permanent);
    assert!(providers(&g, changeling).is_empty());
    let later = spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
    assert_eq!(providers(&g, changeling), [later]);
}

fn verify_payment(g: &mut Game, tap: Action) {
    let payer = g.actor().unwrap();
    let revision = g.revision();
    let attempt = g.observe(payer).attempt.unwrap().attempt_id;
    let before = g.snapshot();
    let options = Default::default();
    let plan = g
        .plan_mana_payment(payer, revision, attempt, &options)
        .unwrap();
    assert_eq!(g.snapshot(), before);
    assert_eq!(plan.status, rustmage::AutoTapStatus::Completed, "{plan:?}");
    assert_eq!(plan.actions.first(), Some(&tap));
    let mut manual = g.clone();
    for action in &plan.actions {
        branch(&mut manual, action.clone());
    }
    assert_eq!(
        g.auto_pay_mana(payer, revision, attempt, &options).unwrap(),
        plan
    );
    assert_eq!(g.snapshot(), manual.snapshot());
    manual.restore(&before).unwrap();
    assert_eq!(manual.snapshot(), before);
}

#[test]
fn a_granted_tap_can_fund_a_spell_only_while_its_recipient_can_tap() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &MANA_GRANT)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        g.state.players[p.index()].mana = [0; 6];
        let grantor = spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
        let card = put(&mut g, p, "Goblin Assailant", Zone::Battlefield);
        let opt = put(&mut g, p, "Opt", Zone::Hand);
        let cast = Action::AnnounceCast { card: opt };
        let source = g.object_ref(grantor);
        let tap = |production| Action::TapGrantedMana {
            card,
            grantor: source,
            production,
        };
        let blue = tap([0, 1, 0, 0, 0, 0]);
        assert!(g.observe(p.other()).actions.is_empty());
        let menu = g.observe(p).actions;
        for color in 0..5 {
            let mut output = [0; 6];
            output[color] = 1;
            assert!(menu.contains(&tap(output)));
        }
        reject(&mut g, tap([0, 0, 0, 0, 0, 1]));
        let mut sick = g.clone();
        sick.state.objects[card as usize].summoning_sick = true;
        reject(&mut sick, blue.clone());
        reject(&mut sick, cast.clone());
        let mut removed = g.clone();
        removed.move_object(grantor, Zone::Exile);
        reject(&mut removed, blue.clone());
        reject(&mut removed, cast.clone());
        branch(&mut g, cast);
        verify_payment(&mut g, blue);
        assert!(g.state.objects[card as usize].tapped);
        assert!(!g.state.objects[grantor as usize].tapped);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        assert_eq!(g.state.stack.len(), 1);
    }
}

#[test]
fn subtype_mana_visits_only_matching_providers_after_one_index_pass() {
    // Non-Goblin providers separate the number of grants from the army size.
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &MANA_GRANT)]);
    let p = Player::P0;
    for width in [1, 40, 171] {
        for (providers, recipients) in [(1, width), (width, 1), (width, width)] {
            let mut g = scenario(p);
            let sources: Vec<_> = (0..providers)
                .map(|_| spawn(&mut g, p, Card::HillGiant, Zone::Battlefield))
                .collect();
            let army: Vec<_> = (0..width)
                .map(|i| {
                    put(
                        &mut g,
                        p,
                        if i < recipients {
                            "Goblin Assailant"
                        } else {
                            "Bear Cub"
                        },
                        Zone::Battlefield,
                    )
                })
                .collect();
            let rival = put(&mut g, p.other(), "Goblin Assailant", Zone::Battlefield);
            let emitted = providers * recipients;
            let budget = 200 * g.state.objects.len() + 20 * emitted;
            for attacking in [false, true] {
                if attacking {
                    g.state.attackers.extend(army.iter().map(|&card| Attacker {
                        card,
                        defender: Some(CombatDefender::Player(p.other())),
                        blocked: false,
                    }));
                }
                Game::limit_next_legality_check(budget);
                let layers = g
                    .check_work(|| ability_evaluation::evaluate_abilities(&g))
                    .expect("bounded layer-six evaluation");
                Game::take_mana_grant_provider_rows();
                let before = ability_evaluation::EVALUATION_COUNT.get();
                Game::limit_next_legality_check(budget);
                g.check_work(|| {
                    let query = g.characteristic_query();
                    for (i, &id) in army.iter().chain(&sources).chain([&rival]).enumerate() {
                        let grants = query.mana_grants(id);
                        if i == 0 {
                            // No other recipient's grants are materialized.
                            assert_eq!(Game::take_mana_grant_provider_rows(), providers);
                        }
                        let expected = if i < recipients { &sources[..] } else { &[] };
                        assert_eq!(
                            layers.result.objects[id as usize].mana.len(),
                            expected.len()
                        );
                        assert!(
                            grants
                                .iter()
                                .map(|row| row.source.card)
                                .eq(expected.iter().copied())
                        );
                    }
                })
                .unwrap_or_else(|| panic!(
                    "mana query exhausted {budget} units with {width} creatures, {providers} providers, {recipients} recipients, attacking={attacking} after {} provider visits",
                    Game::take_mana_grant_provider_rows()
                ));
                assert_eq!(ability_evaluation::EVALUATION_COUNT.get(), before);
                let visited = Game::take_mana_grant_provider_rows();
                assert_eq!(visited + providers, emitted);
                if !attacking && emitted <= width {
                    Game::take_mana_grant_provider_rows();
                    let actions = g.legal_actions();
                    assert_eq!(
                        actions
                            .iter()
                            .filter(|action| matches!(action, Action::TapGrantedMana { .. }))
                            .count(),
                        5 * emitted,
                    );
                    let visited = Game::take_mana_grant_provider_rows();
                    assert!(
                        visited <= providers + emitted,
                        "{visited} provider visits in the menu for {emitted} grants"
                    );
                }
            }
        }
    }
}
