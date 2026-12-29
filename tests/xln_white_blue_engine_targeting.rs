use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const STORMTAMER_RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            colored: [0, 1, 0, 0, 0, 0],
            mana_component: true,
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(
            TargetRule::SpellOrAbilityTargetsYouOrControlledCreature,
        )),
        program: &[Instruction::Counter],
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        sorcery: false,
        exhaust: false,
        cycling: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

const ONE_PLAYER: TargetPlan = TargetPlan::Single(TargetSpec::one(TargetRule::PLAYER));
const TARGETED_ACTIVATION: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        targets: ONE_PLAYER,
        program: &[Instruction::LoseLife(
            PlayerSet::Targeted,
            AmountValue::Fixed(1),
        )],
        cost: ActivationCost::ZERO,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        sorcery: false,
        exhaust: false,
        cycling: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

const CREATURE: TargetSpec = TargetSpec::one(TargetRule::CREATURE);
const TWO_CREATURES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[CREATURE, CREATURE]),
        &[Instruction::all_targets(TargetMove::Hand)],
    ),
    ..CardRules::EMPTY
};

fn activation(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

#[test]
fn stack_incidence_admits_a_paid_counter_of_an_activated_ability_targeting_you() {
    let defender = Card::from_name("Cerulean Drake").unwrap();
    let _rules = fixture_rules::activate(&[
        (defender, &STORMTAMER_RULES),
        (Card::GrizzlyBears, &TARGETED_ACTIVATION),
    ]);
    let attacker = Player::P0;
    let player = attacker.other();
    let mut game = scenario(attacker);
    let guard = spawn(&mut game, player, defender, Zone::Battlefield);
    let source = spawn(&mut game, attacker, Card::GrizzlyBears, Zone::Battlefield);
    act(&mut game, activation(source));
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(player),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    let attack_id = game.state.stack.last().unwrap().id;
    act(&mut game, Action::Pass);
    act(&mut game, activation(guard));
    let action = Action::ChooseTarget {
        target: Target::Stack(attack_id),
    };
    let index = game
        .legal_actions()
        .iter()
        .position(|option| option == &action)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, action);
    assert_eq!(indexed.snapshot(), game.snapshot());
    pay(&mut game);
    assert_eq!(game.object_view(guard).zone, Zone::Graveyard);
    let player_life = game.state.players[player.index()].life;
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, player_life);
    assert_eq!(game.object_view(source).zone, Zone::Battlefield);
}

#[test]
fn sacrificing_the_only_qualifying_creature_unbinds_the_counter_but_the_second_target_survives() {
    let defender = Card::from_name("Cerulean Drake").unwrap();
    let _rules =
        fixture_rules::activate(&[(defender, &STORMTAMER_RULES), (Card::Shock, &TWO_CREATURES)]);
    let attacker = Player::P0;
    let player = attacker.other();
    let mut game = scenario(attacker);
    let guard = spawn(&mut game, player, defender, Zone::Battlefield);
    let other = spawn(&mut game, attacker, Card::GrizzlyBears, Zone::Battlefield);
    let spell = spawn(&mut game, attacker, Card::Shock, Zone::Hand);
    announce(
        &mut game,
        spell,
        &[Target::Card(guard), Target::Card(other)],
    );
    act(&mut game, Action::Pass);

    let mut changed_control = game.clone();
    changed_control.change_controller(changed_control.object_ref(guard), attacker);
    let comparison_guard = spawn(&mut changed_control, player, defender, Zone::Battlefield);
    reject(&mut changed_control, activation(comparison_guard));

    act(&mut game, activation(guard));
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Spell(spell),
        },
    );
    pay(&mut game);
    assert_eq!(game.object_view(guard).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(other).zone, Zone::Hand);
}

const AXIS_EXCHANGE: CardRules = CardRules {
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_UPKEEP,
        targets: TargetPlan::Single(TargetSpec {
            rule: TargetRule::PLAYER,
            min: 2,
            max: 2,
        }),
        program: &[
            Instruction::may_if(OptionalCondition::ExchangePlayerLifeTotals(0), 1),
            Instruction::ExchangeTargetPlayersLifeTotals(0),
        ],
    }],
    ..CardRules::EMPTY
};

fn exchange_upkeep(reverse: bool) -> Game {
    let mut game = scenario(Player::P0);
    put(&mut game, Player::P0, "Arcane Signet", Zone::Battlefield);
    game.state.players[Player::P0.index()].life = 24;
    game.state.players[Player::P1.index()].life = 13;
    game.begin_step(Step::Upkeep);
    game.give_priority();
    game.prepare_triggers();
    let first = if reverse { Player::P1 } else { Player::P0 };
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(first),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(first),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(first.other()),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    game
}

#[test]
fn two_required_surviving_player_targets_exchange_life_atomically_or_decline() {
    let axis = Card::from_name("Arcane Signet").unwrap();
    let _rules = fixture_rules::activate(&[(axis, &AXIS_EXCHANGE)]);
    let actor = Player::P0;
    let accept = Action::ChooseOptional { accept: true };
    for reverse in [false, true] {
        let mut game = exchange_upkeep(reverse);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        let saved = game.snapshot();
        let mut declined = game.clone();
        act(&mut declined, Action::ChooseOptional { accept: false });
        assert_eq!(declined.state.players[0].life, 24);
        assert_eq!(declined.state.players[1].life, 13);

        let mut indexed = game.clone();
        let index = game
            .legal_actions()
            .iter()
            .position(|offered| *offered == accept)
            .unwrap();
        indexed.apply_index(actor, game.revision(), index).unwrap();
        act(&mut game, accept.clone());
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert_eq!(game.state.players[0].life, 13);
        assert_eq!(game.state.players[1].life, 24);
        indexed.restore(&saved).unwrap();
        act(&mut indexed, accept.clone());
        assert_eq!(game.snapshot(), indexed.snapshot());
    }

    let mut prohibited = exchange_upkeep(false);
    put(
        &mut prohibited,
        actor,
        "Knight of Dusk's Shadow",
        Zone::Battlefield,
    );
    settle(&mut prohibited);
    assert_eq!(prohibited.state.players[0].life, 24);
    assert_eq!(prohibited.state.players[1].life, 13);

    let mut stale = exchange_upkeep(false);
    let ward = put(&mut stale, actor.other(), "Lazotep Plating", Zone::Hand);
    act(&mut stale, Action::Pass);
    cast(&mut stale, ward, None);
    settle(&mut stale);
    assert_eq!(stale.state.players[0].life, 24);
    assert_eq!(stale.state.players[1].life, 13);
}

const BLINK_FOR_PIRATE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::YOUR_CREATURE)),
        &[
            Instruction::BlinkFollowingPublicMoveRememberExiledSubtype(CreatureType::printed(
                "Pirate",
            )),
            Instruction::Draw(PlayerSet::Controller, AmountValue::MovedCount),
        ],
    ),
    ..CardRules::EMPTY
};

fn choose_entry_type(name: &'static str) -> Action {
    Action::ChooseEntryValue {
        value: EntryChoiceValue::CreatureType(CreatureType::printed(name)),
    }
}

#[test]
fn blink_remembers_successfully_exiled_subtype_across_the_owners_new_entry_choice() {
    let blink = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(blink, &BLINK_FOR_PIRATE)]);
    let owner = Player::P0;
    let actor = owner.other();
    for (before, after, drawn) in [("Pirate", "Bear", 1), ("Bear", "Pirate", 0)] {
        let mut game = scenario(owner);
        let automaton = put(&mut game, owner, "Adaptive Automaton", Zone::Hand);
        cast(&mut game, automaton, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        act(&mut game, choose_entry_type(before));
        assert!(game.object_view(automaton).has_subtype(before));
        let exact = game.object_ref(automaton);
        game.change_controller(exact, actor);

        let spell = spawn(&mut game, actor, blink, Zone::Hand);
        act(&mut game, Action::Pass);
        cast(&mut game, spell, Some(Target::Card(automaton)));
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.state.pending, Pending::EntryValue { player: owner });
        assert_eq!(game.object_view(automaton).zone, Zone::Exile);
        assert_eq!(game.state.players[actor.index()].cards_drawn_this_turn, 0);

        let choice = choose_entry_type(after);
        let index = game
            .legal_actions()
            .iter()
            .position(|option| *option == choice)
            .unwrap();
        let saved = game.snapshot();
        let mut indexed = game.clone();
        indexed.apply_index(owner, game.revision(), index).unwrap();
        act(&mut game, choice.clone());
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert_eq!(game.object_view(automaton).controller, owner);
        assert!(game.object_view(automaton).has_subtype(after));
        assert_ne!(game.object_ref(automaton), exact);
        assert_eq!(
            game.state.players[actor.index()].cards_drawn_this_turn,
            drawn
        );
        indexed.restore(&saved).unwrap();
        act(&mut indexed, choice);
        assert_eq!(game.snapshot(), indexed.snapshot());
    }
}

#[test]
fn a_pirate_token_that_cannot_return_still_supplies_the_blink_exile_receipt() {
    let blink = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(blink, &BLINK_FOR_PIRATE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let pirate = spawn(
        &mut game,
        player,
        Card::from_catalogue_id(9839),
        Zone::Battlefield,
    );
    assert!(game.object_view(pirate).has_subtype("Pirate"));
    assert!(game.object_view(pirate).is_token());
    let spell = spawn(&mut game, player, blink, Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(pirate)));

    let mut stale = game.clone();
    stale.move_object(pirate, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.state.players[player.index()].cards_drawn_this_turn, 0);

    settle(&mut game);
    assert_ne!(game.object_view(pirate).zone, Zone::Battlefield);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
}

const WIDE_PERMANENT_PLAN: TargetPlan = TargetPlan::Single(TargetSpec {
    rule: TargetRule::permanent(0, TargetRelation::Any),
    min: 1,
    max: 32,
});

const WIDE_PERMANENT_TARGETS: CardRules = CardRules {
    effect: Effect::Spell(
        WIDE_PERMANENT_PLAN,
        &[Instruction::all_targets(TargetMove::Hand)],
    ),
    ..CardRules::EMPTY
};
const WIDE_TYPE_FORMS: CardRules = CardRules {
    effect: Effect::Spell(WIDE_PERMANENT_PLAN, &[Instruction::MakeTargetsTreasure]),
    ..CardRules::EMPTY
};

#[test]
fn exact_creature_stack_incidence_does_not_scan_unrelated_artifact_type_providers_per_target() {
    let defender = Card::from_name("Cerulean Drake").unwrap();
    let converter = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[
        (defender, &STORMTAMER_RULES),
        (Card::Shock, &WIDE_PERMANENT_TARGETS),
        (converter, &WIDE_TYPE_FORMS),
    ]);
    let attacker = Player::P0;
    let player = attacker.other();
    for (width, unrelated_forms) in [(8, 0), (24, 0), (24, 24)] {
        let mut game = scenario(attacker);
        let guard = spawn(&mut game, player, defender, Zone::Battlefield);
        for _ in 0..width {
            put(
                &mut game,
                player,
                "Encroaching Mycosynth",
                Zone::Battlefield,
            );
        }
        if unrelated_forms != 0 {
            let unrelated: Vec<_> = (0..unrelated_forms)
                .map(|_| Target::Card(put(&mut game, attacker, "Forest", Zone::Battlefield)))
                .collect();
            let forms = spawn(&mut game, attacker, converter, Zone::Hand);
            announce(&mut game, forms, &unrelated);
            settle(&mut game);
        }
        let mut targets: Vec<_> = (0..width)
            .map(|_| Target::Card(put(&mut game, player, "Arcane Signet", Zone::Battlefield)))
            .collect();
        let creature = put(&mut game, player, "Arcane Signet", Zone::Battlefield);
        let aura = put(&mut game, attacker, "Zoetic Glyph", Zone::Hand);
        cast(&mut game, aura, Some(Target::Card(creature)));
        settle(&mut game);
        assert!(game.is_creature(creature));
        targets.push(Target::Card(creature));
        let spell = spawn(&mut game, attacker, Card::Shock, Zone::Hand);
        announce(&mut game, spell, &targets);

        let mut stale = game.clone();
        stale.move_object(creature, Zone::Hand);
        let mut unanimated = game.clone();
        unanimated.move_object(aura, Zone::Exile);
        for (branch, valid) in [(&game, true), (&stale, false), (&unanimated, false)] {
            let packet = branch.activation_packet(player, guard, 0);
            let mut choices = Vec::new();
            Game::take_characteristic_provider_rows();
            Game::take_characteristic_relation_rows();
            // Include fixed stack/source work, one pass over exact target
            // bindings, and one pass to index the unrelated form rows.
            let allowance = 64 + 24 * (width + 1) + 4 * unrelated_forms;
            Game::limit_next_legality_check(allowance);
            let complete = branch.check_work(|| {
                ability_evaluation::during_visit(branch, || {
                    branch.visit_item_targets(
                        &packet,
                        TargetRule::SpellOrAbilityTargetsYouOrControlledCreature,
                        |target| {
                            choices.push(target);
                            false
                        },
                    );
                });
            });
            let relations = Game::take_characteristic_relation_rows();
            assert_eq!(
                complete,
                Some(()),
                "scope exceeded {allowance} with {width} providers, {unrelated_forms} linked forms and {relations} examined relation rows",
            );
            if valid {
                assert_eq!(choices, vec![Target::Spell(spell)]);
            } else {
                assert!(choices.is_empty());
            }
            let reads = Game::take_characteristic_provider_rows();
            assert!(
                reads <= width + 1,
                "{width} providers and {reads} examined rows"
            );
            assert!(
                relations <= width + unrelated_forms + 4,
                "{width} providers, {unrelated_forms} unrelated forms and {relations} examined relation rows"
            );
        }
    }
}

#[test]
fn fugitive_droid_reads_type_providers_once_for_all_targets_of_a_spell() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &WIDE_PERMANENT_TARGETS)]);
    let caster = Player::P0;
    let defender = caster.other();
    for (providers, width, lands) in [
        (8, 8, false),
        (8, 24, false),
        (24, 24, false),
        (24, 24, true),
    ] {
        let mut game = scenario(caster);
        let guard = put(&mut game, defender, "Fugitive Droid", Zone::Battlefield);
        for _ in 0..providers {
            put(
                &mut game,
                if lands { defender } else { caster },
                "Encroaching Mycosynth",
                Zone::Battlefield,
            );
        }
        let targets: Vec<_> = (0..width)
            .map(|_| {
                Target::Card(put(
                    &mut game,
                    defender,
                    if lands { "Plains" } else { "Phyrexian Arena" },
                    Zone::Battlefield,
                ))
            })
            .collect();
        let spell = spawn(&mut game, caster, Card::Shock, Zone::Hand);
        announce(&mut game, spell, &targets);
        let mut artifacts = game.clone();
        put(
            &mut artifacts,
            defender,
            "Encroaching Mycosynth",
            Zone::Battlefield,
        );

        for (world, valid) in [(&game, false), (&artifacts, !lands)] {
            let packet = world.activation_packet(defender, guard, 0);
            let TargetPlan::Single(spec) = world.object_view(guard).card.activation(0).targets
            else {
                panic!("expected a single spell target");
            };
            let mut choices = Vec::new();
            Game::take_characteristic_provider_rows();
            let allowance = 80 + 48 * (providers + width);
            Game::limit_next_legality_check(allowance);
            let complete = world.check_work(|| {
                ability_evaluation::during_visit(world, || {
                    world.visit_item_targets(&packet, spec.rule, |target| {
                        choices.push(target);
                        false
                    });
                });
            });
            let rows = Game::take_characteristic_provider_rows();
            assert!(
                rows <= providers + 2,
                "{providers} providers, {width} targets read {rows} provider rows"
            );
            assert_eq!(
                complete,
                Some(()),
                "{providers} providers and {width} targets"
            );
            assert_eq!(
                choices,
                if valid {
                    vec![Target::Spell(spell)]
                } else {
                    vec![]
                }
            );
        }
    }
}

#[test]
fn exact_planeswalker_stack_incidence_reads_loyalty_type_providers_once() {
    let definition = Card::from_name("Cerulean Drake").unwrap();
    let _rules = fixture_rules::activate(&[
        (definition, &STORMTAMER_RULES),
        (Card::Shock, &WIDE_PERMANENT_TARGETS),
    ]);
    let caster = Player::P0;
    let defender = caster.other();
    for (providers, walkers) in [(8, 8), (8, 24), (24, 24)] {
        let mut game = scenario(caster);
        let guard = spawn(&mut game, defender, definition, Zone::Battlefield);
        put(&mut game, defender, "Mirror Box", Zone::Battlefield);
        put(
            &mut game,
            caster,
            "Leyline of Anticipation",
            Zone::Battlefield,
        );
        for _ in 0..providers {
            put(
                &mut game,
                defender,
                "Encroaching Mycosynth",
                Zone::Battlefield,
            );
        }
        let targets: Vec<_> = (0..walkers)
            .map(|_| {
                let walker = put(
                    &mut game,
                    defender,
                    "Chandra, Novice Pyromancer",
                    Zone::Battlefield,
                );
                game.add_counter(walker, CounterKind::Loyalty, 4);
                Target::Card(walker)
            })
            .collect();
        let spell = spawn(&mut game, caster, Card::Shock, Zone::Hand);
        announce(&mut game, spell, &targets);

        let counter_targets = |game: &Game| {
            let mut choices = Vec::new();
            ability_evaluation::during_visit(game, || {
                let source = game.activation_packet(defender, guard, 0);
                game.visit_item_targets(
                    &source,
                    TargetRule::SpellOrAbilityTargetsYouOrControlledCreature,
                    |target| {
                        choices.push(target);
                        false
                    },
                );
            });
            choices
        };
        Game::take_loyalty_kind_provider_rows();
        assert!(counter_targets(&game).is_empty());
        let reads = Game::take_loyalty_kind_provider_rows();
        assert!(
            (providers..=providers + 2).contains(&reads),
            "{providers} providers, {walkers} bound walkers and {reads} provider rows",
        );

        let spark = put(&mut game, caster, "Spark Rupture", Zone::Hand);
        cast(&mut game, spark, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.object_view(spark).zone, Zone::Battlefield);
        let Target::Card(walker) = targets[0] else {
            unreachable!()
        };
        assert!(game.is_creature(walker));
        assert!(!game.object_view(walker).printed_abilities_available());
        assert!(counter_targets(&game).contains(&Target::Spell(spell)));
        game.move_object(spark, Zone::Exile);
        assert!(counter_targets(&game).is_empty());
    }
}

const TARGET_BUNDLE_WIDTH_PROVIDER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentTargetSubtypeBundleTax {
            subtype: CreatureType::printed("Merfolk"),
            generic: 2,
        }],
    }],
    ..CardRules::EMPTY
};

const WIDTH_CREATURE_TARGET: TargetPlan = TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE));
const WIDTH_SPELL: CardRules = CardRules {
    effect: Effect::Spell(
        WIDTH_CREATURE_TARGET,
        &[Instruction::Damage {
            amount: AmountValue::Fixed(1),
            mode: DamageMode::Normal,
        }],
    ),
    ..CardRules::EMPTY
};
const WIDTH_ACTIVATION: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: WIDTH_CREATURE_TARGET,
        program: &[Instruction::Damage {
            amount: AmountValue::Fixed(1),
            mode: DamageMode::Normal,
        }],
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        sorcery: false,
        exhaust: false,
        cycling: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn subtype_tax_prices_a_wide_plain_spell_and_direct_activation_by_shared_funding_facts() {
    let provider = Card::from_name("Merfolk Trickster").unwrap();
    let _rules = fixture_rules::activate(&[
        (provider, &TARGET_BUNDLE_WIDTH_PROVIDER),
        (Card::Shock, &WIDTH_SPELL),
        (Card::HillGiant, &WIDTH_ACTIVATION),
    ]);
    let actor = Player::P0;
    let opponent = actor.other();
    for width in [8, 24] {
        for unrelated_sources in [5, 24] {
            let mut game = scenario(actor);
            let source = spawn(&mut game, actor, Card::HillGiant, Zone::Battlefield);
            let spell = spawn(&mut game, actor, Card::Shock, Zone::Hand);
            let provider = spawn(&mut game, opponent, provider, Zone::Battlefield);
            let taxed: Vec<_> = (0..width)
                .map(|_| {
                    put(
                        &mut game,
                        opponent,
                        "Merfolk Secretkeeper",
                        Zone::Battlefield,
                    )
                })
                .collect();
            let ordinary: Vec<_> = (0..width)
                .map(|_| put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield))
                .collect();
            for _ in 0..unrelated_sources {
                put(
                    &mut game,
                    opponent,
                    "Knight of Dusk's Shadow",
                    Zone::Battlefield,
                );
            }
            game.state.players[actor.index()].mana = [0, 0, 0, 1, 0, 0];
            let direct = |id| Action::Activate {
                card: source,
                ability: 0,
                target: Some(Target::Card(id)),
                payment: [0; 6],
                counter_payment: Counters::default(),
            };

            Game::take_activation_tax_provider_rows();
            let offered = game.legal_actions();
            let rows = Game::take_activation_tax_provider_rows();
            assert!(
                rows <= 8 * (unrelated_sources + 1),
                "{width} choices and {rows} static rows"
            );
            assert!(ordinary.iter().all(|&id| offered.contains(&direct(id))));
            assert!(taxed.iter().all(|&id| !offered.contains(&direct(id))));
            reject(&mut game, direct(provider));
            assert!(Game::take_activation_tax_provider_rows() <= 8 * (unrelated_sources + 1));

            let mut spell_branch = game.clone();
            act(&mut spell_branch, Action::AnnounceCast { card: spell });
            let bind = |id| Action::ChooseTarget {
                target: Target::Card(id),
            };
            Game::take_target_payment_proofs();
            let offered = spell_branch.legal_actions();
            let proofs = Game::take_target_payment_proofs();
            assert_eq!(
                proofs, 2,
                "{width} candidates must share two exact price classes"
            );
            assert!(ordinary.iter().all(|&id| offered.contains(&bind(id))));
            assert!(taxed.iter().all(|&id| !offered.contains(&bind(id))));
            reject(&mut spell_branch, bind(taxed[0]));
            assert_eq!(Game::take_target_payment_proofs(), 1);

            act(&mut game, direct(ordinary[0]));
            settle(&mut game);
            assert!(game.object_view(source).tapped);
            assert_eq!(game.object_view(ordinary[0]).damage, 1);
        }
    }
}

#[test]
fn subtype_tax_does_not_revisit_equivalent_maskwood_nexuses_for_each_real_target() {
    let provider = Card::from_name("Merfolk Trickster").unwrap();
    let _rules = fixture_rules::activate(&[
        (provider, &TARGET_BUNDLE_WIDTH_PROVIDER),
        (Card::Shock, &WIDTH_SPELL),
    ]);
    let actor = Player::P0;
    let opponent = actor.other();
    for width in [8, 24] {
        let mut control = None;
        for nexuses in [1, 12, 24] {
            let mut game = scenario(actor);
            spawn(&mut game, opponent, provider, Zone::Battlefield);
            let targets: Vec<_> = (0..width)
                .map(|_| put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield))
                .collect();
            for _ in 0..nexuses {
                put(&mut game, opponent, "Maskwood Nexus", Zone::Battlefield);
            }
            assert!(game.object_view(targets[0]).has_subtype("Merfolk"));
            let spell = spawn(&mut game, actor, Card::Shock, Zone::Hand);
            game.state.players[actor.index()].mana = [0, 0, 0, 1, 0, 2];
            act(&mut game, Action::AnnounceCast { card: spell });

            Game::take_creature_subtype_provider_rows();
            let options = game.legal_actions();
            let reads = Game::take_creature_subtype_provider_rows();
            let binds: Vec<_> = targets
                .iter()
                .map(|&id| {
                    options.contains(&Action::ChooseTarget {
                        target: Target::Card(id),
                    })
                })
                .collect();
            assert!(binds.iter().all(|&offered| offered));
            if let Some((expected, reads_with_one)) = &control {
                assert_eq!(&binds, expected);
                assert_eq!(
                    reads, *reads_with_one,
                    "{width} targets, {nexuses} equivalent grants"
                );
            } else {
                assert!(
                    reads >= width,
                    "the played menu must actually classify its recipients"
                );
                control = Some((binds, reads));
            }

            act(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(targets[0]),
                },
            );
            pay(&mut game);
            assert_eq!(game.state.players[actor.index()].mana, [0; 6]);
            settle(&mut game);
            assert_eq!(game.object_view(targets[0]).damage, 1);
        }
    }
}

#[test]
fn repeated_exact_stack_bindings_share_one_creature_type_timeline() {
    const TARGET_PHYSICAL: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::permanent(
                0,
                TargetRelation::Any,
            ))),
            &[],
        ),
        ..CardRules::EMPTY
    };
    let defender = Card::from_name("Cerulean Drake").unwrap();
    let _scope = fixture_rules::activate(&[
        (defender, &STORMTAMER_RULES),
        (Card::Shock, &TARGET_PHYSICAL),
    ]);
    let attacker = Player::P0;
    let player = attacker.other();
    const SAME_TYPES: AnimationSpec = AnimationSpec {
        artifact: false,
        creature_types: AnimationCreatureTypes::Unchanged,
        base: None,
        keywords: Keywords::NONE,
        duration: AnimationDuration::EndOfTurn,
    };
    for (bindings, local_forms) in [(8, 8), (24, 8), (8, 24), (24, 24)] {
        let mut game = scenario(attacker);
        let guard = spawn(&mut game, player, defender, Zone::Battlefield);
        let signet = put(&mut game, player, "Arcane Signet", Zone::Battlefield);
        let reference = game.object_ref(signet);
        for _ in 0..local_forms {
            game.change_object_form(
                reference,
                SAME_TYPES,
                characteristic_layers::AnimationTypeMode::PreserveCardTypes,
            );
        }
        game.state.players[attacker.index()].mana = [0, 0, 0, bindings, 0, 0];
        for _ in 0..bindings {
            let spell = spawn(&mut game, attacker, Card::Shock, Zone::Hand);
            cast(&mut game, spell, Some(Target::Card(signet)));
        }

        let mut creature = game.clone();
        creature.change_object_form(
            reference,
            AnimationSpec {
                base: Some((2, 2)),
                ..SAME_TYPES
            },
            characteristic_layers::AnimationTypeMode::AddCreature,
        );
        for (world, expected) in [(&game, 0), (&creature, bindings)] {
            for (rule, expected) in [
                (
                    TargetRule::SpellOrAbilityTargetsYouOrControlledCreature,
                    expected,
                ),
                (
                    TargetRule::SpellTargetsPermanent {
                        controller: CastRelation::Any,
                        kinds: 1,
                    },
                    expected,
                ),
                (
                    TargetRule::SpellTargetsPermanent {
                        controller: CastRelation::You,
                        kinds: 1,
                    },
                    expected,
                ),
                (
                    TargetRule::SpellTargetsPermanent {
                        controller: CastRelation::You,
                        kinds: 1 | 16,
                    },
                    bindings,
                ),
                (
                    TargetRule::SpellTargetsPermanent {
                        controller: CastRelation::You,
                        kinds: 0,
                    },
                    bindings,
                ),
            ] {
                ability_evaluation::during_visit(world, || {
                    let packet = world.activation_packet(player, guard, 0);
                    let mut count = 0;
                    Game::take_type_reads();
                    world.visit_item_targets(&packet, rule, |_| {
                        count += 1;
                        false
                    });
                    assert_eq!(count, expected, "{rule:?}");
                    let work = Game::take_type_reads();
                    assert!(
                        work <= 4 * (local_forms + 1) as usize,
                        "{rule:?} with {bindings} exact bindings to one permanent with {local_forms} local forms read {work} type rows"
                    );
                });
            }
        }
    }
}

const MODAL_UNIVERSAL_TYPE: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &rustmage_core::cards::authored::CardExtras {
        entry_choice: Some(EntryChoiceKind::NamedModes(&["Ordinary", "All types"])),
        ..rustmage_core::cards::authored::CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::EntryMode(1),
            StaticAbilityFragment::AllCreatureSubtypesAcrossZones,
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn latest_effective_universal_subtype_source_respects_lignify_and_entry_modes() {
    let modal = Card::from_name("Arcane Signet").unwrap();
    let _rules = fixture_rules::activate(&[(modal, &MODAL_UNIVERSAL_TYPE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let creature = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    for _ in 0..2 {
        put(&mut game, player, "Maskwood Nexus", Zone::Battlefield);
    }
    assert!(game.object_view(creature).has_subtype("Merfolk"));

    let lignify = put(&mut game, player, "Lignify", Zone::Hand);
    cast(&mut game, lignify, Some(Target::Card(creature)));
    settle(&mut game);
    assert!(game.object_view(creature).has_subtype("Treefolk"));
    assert!(!game.object_view(creature).has_subtype("Merfolk"));

    for (mode, expected) in [(0, false), (1, true)] {
        let signet = spawn(&mut game, player, modal, Zone::Hand);
        cast(&mut game, signet, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        act(
            &mut game,
            Action::ChooseEntryValue {
                value: EntryChoiceValue::NamedMode(mode),
            },
        );
        assert_eq!(game.object_view(creature).has_subtype("Merfolk"), expected);
        if expected {
            game.move_object(signet, Zone::Graveyard);
        }
    }
    assert!(game.object_view(creature).has_subtype("Treefolk"));
    assert!(!game.object_view(creature).has_subtype("Merfolk"));
}

#[test]
fn multiple_active_sparks_have_at_most_one_application_in_each_local_type_interval() {
    let definition = Card::from_name("Cerulean Drake").unwrap();
    let convert = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[
        (definition, &STORMTAMER_RULES),
        (Card::Shock, &WIDE_PERMANENT_TARGETS),
        (convert, &WIDE_TYPE_FORMS),
    ]);
    let caster = Player::P0;
    let defender = caster.other();
    for (providers, walkers) in [(8, 8), (8, 24), (24, 24)] {
        let mut game = scenario(caster);
        let guard = spawn(&mut game, defender, definition, Zone::Battlefield);
        put(&mut game, defender, "Mirror Box", Zone::Battlefield);
        for _ in 0..providers {
            put(&mut game, caster, "Spark Rupture", Zone::Battlefield);
        }
        let mut targets: Vec<_> = (0..walkers + 1)
            .map(|_| {
                let walker = put(
                    &mut game,
                    defender,
                    "Chandra, Novice Pyromancer",
                    Zone::Battlefield,
                );
                game.add_counter(walker, CounterKind::Loyalty, 4);
                Target::Card(walker)
            })
            .collect();
        let conversion = spawn(&mut game, caster, convert, Zone::Hand);
        announce(&mut game, conversion, &targets[..walkers]);
        settle(&mut game);
        let Target::Card(witness) = targets.pop().unwrap() else {
            unreachable!()
        };
        assert!(game.is_creature(witness));
        targets.push(Target::Card(witness));
        let spell = spawn(&mut game, caster, Card::Shock, Zone::Hand);
        announce(&mut game, spell, &targets);

        Game::take_loyalty_timeline_rows();
        let mut choices = Vec::new();
        ability_evaluation::during_visit(&game, || {
            let source = game.activation_packet(defender, guard, 0);
            game.visit_item_targets(
                &source,
                TargetRule::SpellOrAbilityTargetsYouOrControlledCreature,
                |target| {
                    choices.push(target);
                    false
                },
            );
        });
        assert_eq!(choices, [Target::Spell(spell)]);
        let rows = Game::take_loyalty_timeline_rows();
        assert!(
            rows <= 5 * (providers + walkers),
            "{providers} active Sparks and {walkers} loyalty-bearing targets visited {rows} timeline rows",
        );
    }
}

#[test]
fn a_later_spark_applies_after_a_played_effect_restores_planeswalker_type() {
    const RESTORE_WALKER_TYPE: CardRules = CardRules {
        effect: Effect::Spell(
            WIDE_PERMANENT_PLAN,
            &[Instruction::AddCharacteristics {
                subject: Subject::Targets,
                addition: CharacteristicAddition {
                    card_types: PLANESWALKER_KIND,
                    creature_types: &[],
                    colors: 0,
                    duration: AnimationDuration::Permanent,
                },
            }],
        ),
        ..CardRules::EMPTY
    };
    let caster = Player::P0;
    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &RESTORE_WALKER_TYPE)]);
    let mut game = scenario(caster);
    let walker = put(
        &mut game,
        caster.other(),
        "Chandra, Novice Pyromancer",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 4);
    let first = put(&mut game, caster, "Spark Rupture", Zone::Hand);
    cast(&mut game, first, None);
    settle(&mut game);
    assert_eq!(game.object_view(walker).kinds, 1);

    let restore = spawn(&mut game, caster, spell, Zone::Hand);
    announce(&mut game, restore, &[Target::Card(walker)]);
    settle(&mut game);
    assert_eq!(game.object_view(walker).kinds, PLANESWALKER_KIND | 1);

    let later = put(&mut game, caster, "Spark Rupture", Zone::Hand);
    cast(&mut game, later, None);
    settle(&mut game);
    assert_eq!(game.object_view(walker).kinds, 1);
    let expected =
        [first, later].map(|id| ability_evaluation::timestamp(&game, game.object_ref(id)));
    let applied: Vec<_> =
        characteristic_layers::loyalty_creature_applications(&game, walker).collect();
    assert_eq!(applied, expected);
}

#[test]
fn same_timestamp_local_changes_precede_the_first_applicable_spark() {
    use characteristic_layers::{CardTypeChange, insert_loyalty_type_changes};
    let mut changes = vec![
        (4, CardTypeChange::Add(PLANESWALKER_KIND)),
        (4, CardTypeChange::Remove(PLANESWALKER_KIND)),
        (4, CardTypeChange::Add(PLANESWALKER_KIND)),
        (6, CardTypeChange::Remove(1)),
        (8, CardTypeChange::Add(PLANESWALKER_KIND)),
    ];
    insert_loyalty_type_changes(PLANESWALKER_KIND, &mut changes, &[1, 2, 4, 4, 5, 9, 10]);
    assert!(matches!(
        changes[4],
        (4, CardTypeChange::LoyaltyPlaneswalkerCreature)
    ));
    let applications = changes
        .into_iter()
        .filter_map(|(time, change)| {
            matches!(change, CardTypeChange::LoyaltyPlaneswalkerCreature).then_some(time)
        })
        .collect::<Vec<_>>();
    assert_eq!(applications, [1, 4, 9]);
}
