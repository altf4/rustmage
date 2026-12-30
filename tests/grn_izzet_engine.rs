//! Shared GRN Izzet stack and announcement rules.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const SPELL_TARGET: TargetPlan = TargetPlan::Single(TargetSpec::one(TargetRule::SPELL));

const COUNTER_DAMAGE: CardRules = CardRules {
    effect: Effect::Spell(
        SPELL_TARGET,
        &[
            Instruction::Counter,
            Instruction::damage_players(PlayerSet::TargetController, 2),
        ],
    ),
    ..CardRules::EMPTY
};
const COPY_SPELL: CardRules = CardRules {
    effect: Effect::Spell(
        SPELL_TARGET,
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: false,
            exceptions: CopyExceptions::NONE,
        }],
    ),
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn counter_damage_uses_the_copy_controller_even_if_the_copy_cannot_be_countered() {
    let fork = Card::from_name("Impulse").unwrap();
    let _rules = fixture_rules::activate(&[(Card::Shock, &COUNTER_DAMAGE), (fork, &COPY_SPELL)]);
    for protected in [false, true] {
        let mut game = scenario(P);
        let original = put(&mut game, P, "Opt", Zone::Hand);
        let copier = spawn(&mut game, P.other(), fork, Zone::Hand);
        let counter = put(&mut game, P, "Shock", Zone::Hand);
        cast(&mut game, original, None);
        act(&mut game, Action::Pass);
        cast(&mut game, copier, Some(Target::Spell(original)));
        pass_pair(&mut game);
        let copy = game.state.stack.last().unwrap();
        assert!(copy.is_copy);
        assert_eq!(copy.controller, P.other());
        let id = copy.id;
        if protected {
            game.state
                .uncounterable_spell_ids
                .get_or_insert_with(Default::default)
                .push(id);
        }
        let before = game.state.players.each_ref().map(|player| player.life);
        cast(&mut game, counter, Some(Target::Stack(id)));
        pass_pair(&mut game);
        assert_eq!(game.state.stack.iter().any(|item| item.id == id), protected);
        assert_eq!(game.object_view(original).zone, Zone::Stack);
        assert_eq!(
            game.state.players.each_ref().map(|player| player.life),
            [before[0], before[1] - 2]
        );
    }
}

const FIXED_DESTINATION_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::OnlyTargeted {
                filter: &CastFilter::InstantSorcery,
                target: CastTarget::Source,
            },
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CopyCastSpellToOtherCreature],
    }],
    ..CardRules::EMPTY
};
const FILTERED_CREATURE: TargetSpec = TargetSpec::one(TargetRule::Filtered {
    base: &TargetRule::CREATURE,
    predicate: &TargetPredicate::WithoutName("Hill Giant"),
});
const REPEATED_TARGETS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[FILTERED_CREATURE, FILTERED_CREATURE]),
        &[],
    ),
    ..CardRules::EMPTY
};

fn spell_copy_trigger_count(game: &Game) -> usize {
    game.state
        .stack
        .iter()
        .filter(|packet| matches!(packet.kind, StackKind::TriggeredAbility { .. }))
        .count()
}

#[test]
fn fixed_spell_copy_uses_all_groups_and_rechecks_eligible_nontargeted_choices() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &FIXED_DESTINATION_OBSERVER),
        (opt, &REPEATED_TARGETS),
    ]);
    let mut game = scenario(P);
    let source = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let forbidden = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let other = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let opposing = put(&mut game, P.other(), "Bear Cub", Zone::Battlefield);
    let spell = spawn(&mut game, P, opt, Zone::Hand);

    let mut unavailable_at_cast = game.clone();
    unavailable_at_cast.move_object(other, Zone::Graveyard);
    announce(
        &mut unavailable_at_cast,
        spell,
        &[Target::Card(source), Target::Card(source)],
    );
    assert_eq!(spell_copy_trigger_count(&unavailable_at_cast), 0);
    let mut mixed = game.clone();
    announce(
        &mut mixed,
        spell,
        &[Target::Card(source), Target::Card(other)],
    );
    assert_eq!(spell_copy_trigger_count(&mixed), 0);

    announce(
        &mut game,
        spell,
        &[Target::Card(source), Target::Card(source)],
    );
    assert_eq!(spell_copy_trigger_count(&game), 1);

    let mut unavailable_at_resolution = game.clone();
    unavailable_at_resolution.move_object(other, Zone::Graveyard);
    pass_pair(&mut unavailable_at_resolution);
    assert_eq!(unavailable_at_resolution.state.pending, Pending::Priority);
    assert_eq!(unavailable_at_resolution.state.stack.len(), 1);

    game.move_object(source, Zone::Graveyard);
    pass_pair(&mut game);
    assert_eq!(game.state.pending, Pending::EffectChoice { player: P });
    let selected = Action::ChooseEffectObject {
        object: game.object_ref(other),
    };
    for id in [forbidden, opposing] {
        let invalid = Action::ChooseEffectObject {
            object: game.object_ref(id),
        };
        reject(&mut game, invalid);
    }

    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == selected)
        .unwrap();
    let checkpoint = game.snapshot();
    let mut fork = game.clone();
    let revision = fork.revision();
    fork.apply_index(P, revision, index).unwrap();
    act(&mut game, selected.clone());
    assert_eq!(game.snapshot(), fork.snapshot());
    fork.restore(&checkpoint).unwrap();
    act(&mut fork, selected);
    assert_eq!(game.snapshot(), fork.snapshot());
    assert_eq!(spell_copy_trigger_count(&game), 0);

    let copy = game.state.stack.last().unwrap();
    assert!(copy.is_copy);
    assert_eq!(
        copy.targets
            .iter()
            .map(|bound| (bound.group, bound.target))
            .collect::<Vec<_>>(),
        [(0, Target::Card(other)), (1, Target::Card(other))]
    );
    assert_eq!(game.state.players[P.index()].spells_cast_this_turn, 1);
    assert_eq!(game.state.stack.len(), 2);
}

const CHOOSE_TARGET_TYPE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::CastChosenCreatureType,
            },
            min: 0,
            max: usize::MAX,
        }),
        &[Instruction::TargetsExactlyX, Instruction::RETURN_TO_HAND],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const SHAPESHIFTER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::CHANGELING,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::Changeling],
    }],
    ..CardRules::EMPTY
};

fn choose_cast_type(name: &str) -> Action {
    Action::ChooseCreatureType {
        creature_type: CreatureType::from_name(name).unwrap(),
    }
}

#[test]
fn cast_type_restricts_the_exact_x_targets_and_survives_spell_copying() {
    let divination = Card::from_name("Divination").unwrap();
    let fork = Card::from_name("Impulse").unwrap();
    let cub = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[
        (divination, &CHOOSE_TARGET_TYPE),
        (fork, &COPY_SPELL),
        (cub, &SHAPESHIFTER),
    ]);
    let mut game = scenario(P);
    let bear = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    let changeling = spawn(&mut game, P.other(), cub, Zone::Battlefield);
    let giant = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    game.record_control(game.object_ref(bear), P, None);
    let spell = spawn(&mut game, P, divination, Zone::Hand);
    let copier = spawn(&mut game, P, fork, Zone::Hand);

    act(&mut game, Action::AnnounceCast { card: spell });
    reject(&mut game, Action::ChooseX { value: 3 });

    let mut no_targets = game.clone();
    act(&mut no_targets, Action::ChooseX { value: 0 });
    act(&mut no_targets, choose_cast_type("Eldrazi"));
    pay(&mut no_targets);
    assert!(no_targets.state.stack.last().unwrap().targets.is_empty());
    settle(&mut no_targets);

    act(&mut game, Action::ChooseX { value: 2 });
    assert_eq!(
        game.state.pending,
        Pending::CastCreatureTypeChoice { player: P }
    );
    reject(&mut game, choose_cast_type("Eldrazi"));
    act(&mut game, choose_cast_type("Bear"));

    let choose_target = |card| Action::ChooseTarget {
        target: Target::Card(card),
    };
    reject(&mut game, Action::FinishTargets);
    reject(&mut game, choose_target(giant));
    act(&mut game, choose_target(bear));
    reject(&mut game, choose_target(bear));
    act(&mut game, choose_target(changeling));
    pay(&mut game);

    cast(&mut game, copier, Some(Target::Spell(spell)));
    pass_pair(&mut game);
    let copy = game.state.stack.last().unwrap();
    assert!(copy.is_copy);
    assert_eq!(copy.x, Some(2));
    assert_eq!(
        copy.cast.unwrap().chosen_creature_type,
        CreatureType::from_name("Bear")
    );

    // The copy has one stale binding. Its other target returns to its owner.
    game.move_object(changeling, Zone::Graveyard);
    pass_pair(&mut game);
    let returned = game.object_view(bear);
    assert_eq!(returned.zone, Zone::Hand);
    assert_eq!(returned.owner, P.other());
    assert_eq!(game.object_view(changeling).zone, Zone::Graveyard);
    assert_eq!(game.object_view(giant).zone, Zone::Battlefield);
    settle(&mut game);
}

const SWITCH_RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::CREATURE,
            min: 0,
            max: 2,
        }),
        &[Instruction::SwitchPowerToughnessUntilEndOfTurn(
            Subject::Targets,
        )],
    ),
    ..CardRules::EMPTY
};
const POWER_GROWTH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
        &[Instruction::grow(Subject::Targets, 2, 0)],
    ),
    ..CardRules::EMPTY
};

#[test]
fn power_toughness_switches_follow_the_current_stats_and_exact_incarnation() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &SWITCH_RULES), (Card::Shock, &POWER_GROWTH)]);
    let mut game = scenario(P);
    let wall = put(&mut game, P, "Goblin Piker", Zone::Battlefield);
    let second = put(&mut game, P, "Goblin Piker", Zone::Battlefield);
    let spell = spawn(&mut game, P, opt, Zone::Hand);
    assert_eq!(stats(&game, wall), (2, 1));
    announce(
        &mut game,
        spell,
        &[Target::Card(wall), Target::Card(second)],
    );
    game.move_object(second, Zone::Exile);
    game.move_object(second, Zone::Battlefield);
    settle(&mut game);
    assert_eq!(stats(&game, wall), (1, 2));
    assert_eq!(stats(&game, second), (2, 1));

    let growth = put(&mut game, P, "Shock", Zone::Hand);
    cast(&mut game, growth, Some(Target::Card(wall)));
    settle(&mut game);
    game.add_counter(wall, CounterKind::PlusOne, 1);
    assert_eq!(stats(&game, wall), (2, 5));
    assert_eq!(
        game.observe(P).power_toughness_switches,
        [game.object_ref(wall)]
    );

    let second_switch = spawn(&mut game, P, opt, Zone::Hand);
    let mut even = game.clone();
    announce(&mut even, second_switch, &[Target::Card(wall)]);
    settle(&mut even);
    assert_eq!(stats(&even, wall), (5, 2));
    assert!(even.observe(P).power_toughness_switches.is_empty());

    let mut returned = game.clone();
    returned.move_object(wall, Zone::Exile);
    returned.move_object(wall, Zone::Battlefield);
    assert_eq!(stats(&returned, wall), (2, 1));
    assert!(returned.observe(P).power_toughness_switches.is_empty());
    announce(&mut returned, second_switch, &[Target::Card(wall)]);
    settle(&mut returned);
    assert_eq!(stats(&returned, wall), (1, 2));
    assert_eq!(
        returned.observe(P).power_toughness_switches,
        [returned.object_ref(wall)]
    );

    game.state.step = Step::End;
    game.give_priority();
    pass_pair(&mut game);
    assert_eq!(stats(&game, wall), (3, 2));
    assert!(game.observe(P).power_toughness_switches.is_empty());
}

const HIT_COUNTER_TRIGGER: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    keywords: Keywords::CANT_BE_BLOCKED,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::permanent(
            1,
            TargetRelation::DamagedPlayer,
        ))),
        program: &[
            Instruction::ExileTargetCardsWithCounter(CounterKind::Hit),
            Instruction::LoseGameIfExiledCardsWithCounter {
                players: PlayerSet::DamagedPlayer,
                kind: CounterKind::Hit,
                minimum: 3,
            },
            Instruction::ShuffleSourceIntoOwnerLibrary,
        ],
    }],
    ..CardRules::EMPTY
};

fn hit_trigger(game: &mut Game, source: CardId, victim: CardId) {
    game.apply_damage_batch(&[DamageEvent {
        source: game.damage_source(source),
        target: Target::Player(P.other()),
        amount: 3,
        combat: true,
        preventable: true,
    }]);
    game.prepare_triggers();
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(victim),
        },
    );
}

#[test]
fn exile_threshold_counts_distinct_owned_cards_instead_of_counters_or_control() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &HIT_COUNTER_TRIGGER)]);
    for owns_target in [false, true] {
        let mut game = scenario(P);
        let source = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
        game.record_control(game.object_ref(source), P, None);
        let owner = if owns_target { P.other() } else { P };
        let victim = put(&mut game, owner, "Hill Giant", Zone::Battlefield);
        game.record_control(game.object_ref(victim), P.other(), None);
        for amount in [4, 1] {
            let old = put(&mut game, P.other(), "Forest", Zone::Exile);
            game.add_counter(old, CounterKind::Hit, amount);
        }
        let unrelated = put(&mut game, P, "Island", Zone::Exile);
        game.add_counter(unrelated, CounterKind::Hit, 1);
        hit_trigger(&mut game, source, victim);
        settle(&mut game);
        assert_eq!(game.object_view(victim).zone, Zone::Exile);
        assert_eq!(game.object_view(victim).owner, owner);
        assert_eq!(game.counter_count(victim, CounterKind::Hit), 1);
        assert_eq!(game.outcome(), owns_target.then_some(Outcome::Winner(P)));
        if !owns_target {
            assert_eq!(game.object_view(source).zone, Zone::Library);
            assert!(
                game.state.players[P.other().index()]
                    .library
                    .contains(&source)
            );
        }
    }
}

#[test]
fn an_exiled_token_does_not_count_and_a_stale_sole_target_cancels_the_shuffle() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &HIT_COUNTER_TRIGGER)]);
    let mut game = scenario(P);
    let source = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let token = Card::from_catalogue_id(5324);
    game.create_tokens(P.other(), token, 1, false);
    let victim = game
        .observe(P)
        .objects
        .into_iter()
        .find(|object| object.zone == Zone::Battlefield && object.card == token)
        .unwrap()
        .id;
    for _ in 0..2 {
        let old = put(&mut game, P.other(), "Forest", Zone::Exile);
        game.add_counter(old, CounterKind::Hit, 1);
    }
    hit_trigger(&mut game, source, victim);

    let mut stale = game.clone();
    stale.move_object(victim, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(source).zone, Zone::Battlefield);

    settle(&mut game);
    assert_eq!(game.outcome(), None);
    assert_eq!(game.counter_count(victim, CounterKind::Hit), 0);
    assert_eq!(game.object_view(source).zone, Zone::Library);
}

#[test]
fn expansion_target_menu_checks_irrelevant_price_providers_once() {
    let work = |game: &Game, expected: &[Action]| {
        let (mut low, mut high) = (0, 1 << 20);
        while low < high {
            let middle = low + (high - low) / 2;
            Game::limit_next_legality_check(middle);
            if game.legal_actions() == expected {
                high = middle;
            } else {
                low = middle + 1;
            }
        }
        Game::limit_next_legality_check(low);
        assert_eq!(game.legal_actions(), expected);
        low
    };
    let added_work = |spells| {
        let mut game = scenario(P);
        game.state.players[P.index()].mana = [0, 64, 0, 0, 0, 0];
        let candidates = (0..spells)
            .map(|_| {
                let spell = put(&mut game, P, "Opt", Zone::Hand);
                cast(&mut game, spell, None);
                Action::ChooseTarget {
                    target: Target::Spell(spell),
                }
            })
            .collect::<Vec<_>>();
        let expansion = put(&mut game, P, "Expansion // Explosion", Zone::Hand);
        act(
            &mut game,
            Action::AnnounceSplit {
                card: expansion,
                half: SplitHalf::Left,
                method: CastMethod::Normal,
                flash_surcharge: false,
            },
        );
        if matches!(game.state.pending, Pending::SpellCost { .. }) {
            choose(&mut game, |action| {
                matches!(action, Action::ChooseSpellCost { .. })
            });
        }
        assert_eq!(game.state.pending, Pending::Targets { player: P });
        let expected = game.legal_actions();
        assert!(candidates.iter().all(|action| expected.contains(action)));

        let baseline = work(&game, &expected);
        [32, 128].map(|providers| {
            let mut with_providers = game.clone();
            for index in 0..providers {
                let (controller, name) = if index % 2 == 0 {
                    (P, "Glorious Anthem")
                } else {
                    (P.other(), "One with the Multiverse")
                };
                put(&mut with_providers, controller, name, Zone::Battlefield);
            }
            work(&with_providers, &expected) - baseline
        })
    };
    let short_stack = added_work(8);
    let long_stack = added_work(48);
    assert!(short_stack[0] > 0);
    // Four times as many providers cost at most four times the work.
    assert!(short_stack[1] <= 4 * short_stack[0], "{short_stack:?}");
    // More qualifying stack packets do not multiply provider work.
    assert_eq!(long_stack, short_stack);
}

#[test]
fn expansion_global_target_tax_shares_one_funding_quote() {
    let mut game = scenario(P);
    game.state.players[P.index()].mana = [0, 64, 0, 0, 0, 0];
    let mut candidates = (0..48)
        .map(|_| {
            let spell = put(&mut game, P, "Opt", Zone::Hand);
            cast(&mut game, spell, None);
            Action::ChooseTarget {
                target: Target::Spell(spell),
            }
        })
        .collect::<Vec<_>>();
    let begin_expansion = |game: &mut Game| {
        let card = put(game, P, "Expansion // Explosion", Zone::Hand);
        act(
            game,
            Action::AnnounceSplit {
                card,
                half: SplitHalf::Left,
                method: CastMethod::Normal,
                flash_surcharge: false,
            },
        );
        if matches!(game.state.pending, Pending::SpellCost { .. }) {
            choose(game, |action| {
                matches!(action, Action::ChooseSpellCost { .. })
            });
        }
        assert_eq!(game.state.pending, Pending::Targets { player: P });
        card
    };

    begin_expansion(&mut game);
    act(&mut game, candidates[0].clone());
    pay(&mut game);
    pass_pair(&mut game);
    let copy = game.state.stack.last().unwrap();
    assert!(copy.is_copy);
    let selected = Action::ChooseTarget {
        target: Target::Stack(copy.id),
    };
    candidates.push(selected.clone());

    let hinata = put(
        &mut game,
        P.other(),
        "Hinata, Dawn-Crowned",
        Zone::Battlefield,
    );
    game.state.players[P.index()].mana = [1, 2, 0, 0, 0, 0];
    let expansion = begin_expansion(&mut game);
    let expected = game.legal_actions();
    assert!(candidates.iter().all(|action| expected.contains(action)));

    // One funding search can index the object records. Doing so independently
    // for every spell cannot fit this allowance.
    Game::limit_next_legality_check(96 * game.state.objects.len());
    let menu = game.legal_action_space();
    assert!(!menu.manual_actions);
    assert_eq!(menu.choices, expected);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(hinata),
        },
    );
    let index = menu
        .choices
        .iter()
        .position(|action| *action == selected)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(P, game.revision(), index).unwrap();
    act(&mut game, selected);
    assert_eq!(indexed.snapshot(), game.snapshot());

    let payment = Action::PayCosts {
        payment: [1, 2, 0, 0, 0, 0],
    };
    act(&mut game, payment.clone());
    act(&mut indexed, payment);
    assert_eq!(indexed.snapshot(), game.snapshot());
    assert_eq!(game.state.players[P.index()].mana, [0; 6]);
    assert_eq!(game.object_view(expansion).zone, Zone::Stack);
}

const MANDATORY_COPY_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::Any,
            filter: CastFilter::OnlyTargeted {
                filter: &CastFilter::InstantSorcery,
                target: CastTarget::Source,
            },
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CopyCastSpellToEachOtherCreature],
    }],
    ..CardRules::EMPTY
};

const MANDATORY_COPY_TARGETS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[TargetSpec::one(TargetRule::CREATURE), FILTERED_CREATURE]),
        &[
            Instruction::damage(1),
            Instruction::SelectGroup(1),
            Instruction::damage(1),
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn sole_cast_target_copies_to_each_eligible_creature_in_the_casters_order() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &MANDATORY_COPY_OBSERVER),
        (opt, &MANDATORY_COPY_TARGETS),
    ]);
    let mut game = scenario(P);
    let opponent = P.other();
    let source = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let forbidden = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let first = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, P, "Savannah Lions", Zone::Battlefield);
    let opposing = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let spell = spawn(&mut game, P, opt, Zone::Hand);

    let mut mixed = game.clone();
    announce(
        &mut mixed,
        spell,
        &[Target::Card(source), Target::Card(first)],
    );
    assert_eq!(spell_copy_trigger_count(&mixed), 0);
    announce(
        &mut game,
        spell,
        &[Target::Card(source), Target::Card(source)],
    );
    assert_eq!(spell_copy_trigger_count(&game), 1);

    let mut empty = game.clone();
    for id in [first, second] {
        empty.move_object(id, Zone::Graveyard);
    }
    pass_pair(&mut empty);
    assert_eq!(empty.state.pending, Pending::Priority);
    assert_eq!(empty.state.stack.len(), 1);

    game.move_object(source, Zone::Graveyard);
    pass_pair(&mut game);
    assert_eq!(game.state.pending, Pending::EffectChoice { player: P });
    let selection = |g: &Game, id| Action::ChooseEffectObject {
        object: g.object_ref(id),
    };
    for id in [forbidden, opposing] {
        let invalid = selection(&game, id);
        reject(&mut game, invalid);
    }
    assert_eq!(
        game.apply(opponent, selection(&game, second)),
        Err(Error::WrongActor)
    );
    let checkpoint = game.snapshot();
    let action = selection(&game, second);
    let index = game
        .legal_actions()
        .iter()
        .position(|choice| *choice == action)
        .unwrap();
    let mut fork = game.clone();
    fork.apply_index(P, game.revision(), index).unwrap();
    act(&mut game, action.clone());
    assert_eq!(fork.snapshot(), game.snapshot());
    fork.restore(&checkpoint).unwrap();
    act(&mut fork, action);
    assert_eq!(fork.snapshot(), game.snapshot());
    let action = selection(&game, first);
    if matches!(game.state.pending, Pending::EffectChoice { .. }) {
        reject(&mut game, Action::FinishEffectChoice);
        act(&mut game, action);
    }

    assert_eq!(spell_copy_trigger_count(&game), 0);
    assert_eq!(game.state.stack.len(), 3);
    for (copy, recipient) in game.state.stack[1..].iter().zip([second, first]) {
        assert!(copy.is_copy);
        assert_eq!(copy.controller, P);
        assert_eq!(
            copy.targets
                .iter()
                .map(|bound| (bound.group, bound.target))
                .collect::<Vec<_>>(),
            [(0, Target::Card(recipient)), (1, Target::Card(recipient))]
        );
    }
    assert_eq!(game.state.players[P.index()].spells_cast_this_turn, 1);
}

#[test]
fn fixed_copy_cohort_uses_original_spell_after_it_is_countered() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &MANDATORY_COPY_OBSERVER),
        (opt, &MANDATORY_COPY_TARGETS),
    ]);
    let mut game = scenario(P);
    let opponent = P.other();
    let source = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let bearer = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let other = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let counter = put(&mut game, opponent, "Counterspell", Zone::Hand);
    let spell = spawn(&mut game, P, opt, Zone::Hand);
    announce(
        &mut game,
        spell,
        &[Target::Card(source), Target::Card(source)],
    );
    act(&mut game, Action::Pass);
    cast(&mut game, counter, Some(Target::Spell(spell)));
    pass_pair(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(spell_copy_trigger_count(&game), 1);
    pass_pair(&mut game);
    assert_eq!(game.state.pending, Pending::Priority);
    assert_eq!(game.state.stack.len(), 1);
    assert!(game.state.stack[0].is_copy);
    assert!(
        game.state.stack[0]
            .targets
            .iter()
            .all(|bound| bound.target == Target::Card(other))
    );
    pass_pair(&mut game);
    assert_eq!(game.object_view(other).zone, Zone::Graveyard);
    assert_eq!(game.object_view(bearer).zone, Zone::Battlefield);
    assert_eq!(game.object_view(source).zone, Zone::Battlefield);
}

const UNRELATED_COPY_OBSERVERS: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::Opponent,
                filter: CastFilter::InstantSorcery,
                ordinal: None,
            },
            targets: TargetPlan::NONE,
            program: &[],
        },
        TriggeredAbility {
            condition: TriggerCondition::OpponentTargetsControlledCreature,
            targets: TargetPlan::NONE,
            program: &[],
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn wide_fixed_copy_cohorts_index_unrelated_target_and_cast_observers_once() {
    let opt = Card::from_name("Opt").unwrap();
    let registry = Card::from_name("Candy Trail").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &MANDATORY_COPY_OBSERVER),
        (opt, &MANDATORY_COPY_TARGETS),
        (registry, &UNRELATED_COPY_OBSERVERS),
    ]);
    for (width, unrelated) in [(12, 12), (36, 12), (12, 60), (36, 60)] {
        let mut game = scenario(P);
        let source = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
        for _ in 0..unrelated {
            spawn(&mut game, P, registry, Zone::Battlefield);
        }
        let recipients: Vec<_> = (0..width)
            .map(|_| put(&mut game, P, "Bear Cub", Zone::Battlefield))
            .collect();
        let spell = spawn(&mut game, P, opt, Zone::Hand);
        announce(
            &mut game,
            spell,
            &[Target::Card(source), Target::Card(source)],
        );
        pass_pair(&mut game);
        assert_eq!(game.state.pending, Pending::EffectChoice { player: P });
        let only_choices = game
            .legal_actions()
            .iter()
            .filter(|action| matches!(action, Action::ChooseEffectObject { .. }))
            .count();
        assert_eq!(only_choices, width);
        for &id in &recipients[..width - 1] {
            let object = game.object_ref(id);
            act(&mut game, Action::ChooseEffectObject { object });
        }

        let object = game.object_ref(recipients[width - 1]);
        let _ = Game::take_relation_reads();
        act(&mut game, Action::ChooseEffectObject { object });
        let reads = Game::take_relation_reads();
        assert!(
            reads <= 128 + 16 * (width + unrelated),
            "{width}/{unrelated} used {reads} reads"
        );
        assert_eq!(spell_copy_trigger_count(&game), 0);
        assert_eq!(game.state.stack.len(), width + 1);
    }
}

#[test]
fn wide_fixed_copy_cohorts_use_one_spell_type_lookup_with_a_matching_observer() {
    const CAST_OR_COPY: CardRules = CardRules {
        effect: Effect::Permanent,
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::InstantSorceryCastOrCopied(CastRelation::You),
            &[],
        )],
        ..CardRules::EMPTY
    };
    let opt = Card::from_name("Opt").unwrap();
    let registry = Card::from_name("Candy Trail").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &MANDATORY_COPY_OBSERVER),
        (opt, &MANDATORY_COPY_TARGETS),
        (registry, &CAST_OR_COPY),
    ]);
    for width in [12, 48] {
        let mut game = scenario(P);
        let source = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
        let listener = spawn(&mut game, P, registry, Zone::Battlefield);
        let recipients: Vec<_> = (0..width)
            .map(|_| put(&mut game, P, "Bear Cub", Zone::Battlefield))
            .collect();
        let spell = spawn(&mut game, P, opt, Zone::Hand);
        announce(
            &mut game,
            spell,
            &[Target::Card(source), Target::Card(source)],
        );
        pass_pair(&mut game);
        assert_eq!(game.state.pending, Pending::EffectChoice { player: P });
        for &id in &recipients[..width - 1] {
            let object = game.object_ref(id);
            act(&mut game, Action::ChooseEffectObject { object });
        }
        let object = game.object_ref(recipients[width - 1]);
        Game::take_stack_spell_batch_rows();
        act(&mut game, Action::ChooseEffectObject { object });
        let reads = Game::take_stack_spell_batch_rows();
        let observed = game
            .state
            .stack
            .iter()
            .chain(game.state.ordering_triggers.iter())
            .chain(game.state.pending_triggers.iter())
            .filter(|packet| packet.source.is_some_and(|source| source.id == listener))
            .count();
        assert_eq!(observed, width + 1);
        assert_eq!(
            game.state
                .stack
                .iter()
                .filter(|packet| packet.is_copy)
                .count(),
            width
        );
        assert!(
            reads <= 12 * width + 60,
            "{width} copies visited {reads} stack rows"
        );
    }
}
