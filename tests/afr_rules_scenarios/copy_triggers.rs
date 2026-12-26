//! Abilities added to a token before entry remain copiable.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::engine::temporary_copy::CopyDeadline;
use rustmage_core::rng::Rng;
use rustmage_core::{cards::*, engine::*};

const END_EXILE: TriggerCondition = TriggerCondition::AtStep {
    step: TriggerStep::EndCombat,
    relation: CastRelation::Any,
    guard: StepGuard::Always,
};
const ATTACK: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::creature_you_control())),
            program: &[
                Instruction::RollDice(DiceRollSpec::D20),
                Instruction::CreateTargetCopyTappedAttackingWithTrigger {
                    ability: 1,
                    nonlegendary: true,
                },
                Instruction::IfDieResult {
                    minimum: 15,
                    maximum: 20,
                    skip: 1,
                },
                Instruction::MayRollAgain,
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::CopiedTemplate(&END_EXILE),
            targets: TargetPlan::NONE,
            program: &[Instruction::ExileBattlefieldSource],
        },
    ],
    ..CardRules::EMPTY
};

const COPY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[Instruction::CreateCopyToken {
            subject: Subject::Targets,
            amount: 1,
        }],
    ),
    ..CardRules::EMPTY
};
const BOOK: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ExileSourceAndNamedArtifacts([
                    "Combat Courier",
                    "Prophetic Prism",
                ]),
                filter: SacrificeFilter {
                    other: true,
                    kinds: 16,
                    keywords: Keywords::NONE,
                    nonland: false,
                    tokens: None,
                    subtype: None,
                    source_only: false,
                    artifact_enchantment_or_token: false,
                },
            }),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokenWithPaidExileTriggers(
            Card::DrakeToken,
        )],
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};
const EYE: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 2)],
        },
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::Upkeep,
                relation: CastRelation::You,
                guard: StepGuard::Always,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 3)],
        },
    ],
    ..CardRules::EMPTY
};
const HAND: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::BeginCombat,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 5)],
    }],
    ..CardRules::EMPTY
};
const IMPOSTOR: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::DECAYED,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControlledLandTapManaBonus([
            1, 0, 0, 0, 0, 0,
        ])],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 7)],
    }],
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn drain(game: &mut Game) {
    for _ in 0..64 {
        if game.state.pending == Pending::Priority
            && game.state.stack.is_empty()
            && game.state.resolving.is_none()
        {
            return;
        }
        choose(game, |a| {
            matches!(a, Action::Pass | Action::PutTrigger { .. })
        });
    }
    panic!("unresolved trigger batch");
}

fn tokens(game: &Game, seat: Player) -> Vec<ObjectView> {
    game.observe(seat)
        .objects
        .into_iter()
        .filter(|row| row.zone == Zone::Battlefield && row.is_token())
        .collect()
}

fn own_step(game: &mut Game, player: Player, step: Step) {
    game.state.active = player;
    game.begin_step(step);
    game.give_priority();
    game.prepare_triggers();
    drain(game);
}

fn copy_token(game: &mut Game, player: Player, recipient: CardId) {
    let spell = put(game, player, "Opt", Zone::Hand);
    announce(game, spell, &[Target::Card(recipient)]);
    drain(game);
}

const fn book_trigger(
    value: StatValue,
    minimum: i128,
    program: &'static [Instruction],
) -> TriggeredAbility {
    TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Expression {
                value,
                minimum: Some(minimum),
                maximum: None,
            },
        },
        targets: TargetPlan::NONE,
        program,
    }
}

#[test]
fn the_two_books_check_gross_life_lost_and_gained_separately_at_the_controllers_end_step() {
    const ZOMBIE: Card = Card::from_catalogue_id(5258);
    const ANGEL: Card = Card::from_catalogue_id(5569);
    const DARK: CardRules = CardRules {
        effect: Effect::Permanent,
        triggers: &[book_trigger(
            StatValue::GrossLifeLostThisTurn,
            2,
            &[Instruction::CreateTokens {
                token: ZOMBIE,
                amount: 1,
                tapped: false,
            }],
        )],
        ..CardRules::EMPTY
    };
    const LIGHT: CardRules = CardRules {
        effect: Effect::Permanent,
        triggers: &[book_trigger(
            StatValue::LifeGainedThisTurn,
            3,
            &[Instruction::CreateTokens {
                token: ANGEL,
                amount: 1,
                tapped: false,
            }],
        )],
        ..CardRules::EMPTY
    };
    const LOSE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::LoseLife(PlayerSet::Controller, 1)],
        ),
        ..CardRules::EMPTY
    };
    const GAIN: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::GainLife(PlayerSet::Controller, 1)],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (named("Short Bow"), &DARK),
        (named("Prophetic Prism"), &LIGHT),
        (Card::Shock, &LOSE),
        (named("Opt"), &GAIN),
    ]);
    for p in [Player::P0, Player::P1] {
        let mut game = scenario(p);
        put(&mut game, p, "Short Bow", Zone::Battlefield);
        put(&mut game, p, "Prophetic Prism", Zone::Battlefield);
        let cast_history = |g: &mut Game, name| {
            let spell = put(g, p, name, Zone::Hand);
            cast(g, spell, None);
            settle(g);
        };
        for event in ["Opt", "Shock", "Opt"] {
            cast_history(&mut game, event);
        }
        let mut below = game.clone();
        own_step(&mut below, p, Step::End);
        assert!(tokens(&below, p).is_empty());
        cast_history(&mut game, "Shock");
        let mut lost = game.clone();
        own_step(&mut lost, p, Step::End);
        assert_eq!(
            tokens(&lost, p).iter().map(|t| t.card).collect::<Vec<_>>(),
            [ZOMBIE]
        );
        cast_history(&mut game, "Opt");
        let mut foreign = game.clone();
        own_step(&mut foreign, p.other(), Step::End);
        assert!(tokens(&foreign, p).is_empty());
        own_step(&mut game, p, Step::End);
        let created = tokens(&game, p);
        assert_eq!(created.len(), 2);
        assert!(created.iter().any(|t| t.card == ANGEL));
        assert!(created.iter().any(|t| t.card == ZOMBIE));
    }
}

#[test]
fn attacking_copies_choose_their_defenders_and_their_exile_trigger_can_be_copied_or_removed() {
    let _rules = fixture_rules::activate(&[(named("Bear Cub"), &ATTACK), (named("Opt"), &COPY)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let attacker = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let target = put(
            &mut game,
            player,
            "Ghalta, Primal Hunger",
            Zone::Battlefield,
        );
        let walker = put(
            &mut game,
            opponent,
            "Kaito, Cunning Infiltrator",
            Zone::Battlefield,
        );
        game.set_counters(walker, Counters::of(CounterKind::Loyalty, 4));
        let walker_defender = CombatDefender::Planeswalker(game.object_ref(walker));
        let enemy = CombatDefender::Player(opponent);
        game.state.step = Step::Attackers;
        game.state.pending = Pending::Attackers;
        act(&mut game, Action::Attack { card: attacker });
        act(&mut game, Action::FinishAttackers);
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        game.state.rng = Rng(0); // 16, then 1
        let mut fizzled = game.clone();
        fizzled.move_object(target, Zone::Exile);
        drain(&mut fizzled);
        assert!(fizzled.observe(opponent).last_dice_roll.is_none());
        assert!(tokens(&fizzled, opponent).is_empty());
        pass_pair(&mut game);
        let choice = Action::ChooseEntryAttackingDefender {
            defender: walker_defender,
        };
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == choice)
            .unwrap();
        let snapshot = game.snapshot();
        let mut indexed = game.clone();
        indexed.apply_index(player, game.revision(), index).unwrap();
        act(&mut game, choice.clone());
        assert_eq!(game.snapshot(), indexed.snapshot());
        indexed.restore(&snapshot).unwrap();
        act(&mut indexed, choice);
        assert_eq!(game.snapshot(), indexed.snapshot());
        let mut declined = game.clone();
        act(&mut declined, Action::ChooseOptional { accept: false });
        drain(&mut declined);
        assert_eq!(tokens(&declined, opponent).len(), 1);

        act(&mut game, Action::ChooseOptional { accept: true });
        act(
            &mut game,
            Action::ChooseEntryAttackingDefender { defender: enemy },
        );
        drain(&mut game);
        let made = tokens(&game, opponent);
        assert_eq!(made.len(), 2);
        for (row, defender) in made.iter().zip([walker_defender, enemy]) {
            assert!(row.tapped && row.attacking);
            assert!(!row.is_legendary());
            assert_eq!(
                row.copied_triggers.as_ref().unwrap().templates()[0].ability,
                1
            );
            assert!(
                game.state
                    .attackers
                    .iter()
                    .any(|a| a.card == row.id && a.defender == Some(defender))
            );
        }
        assert_eq!(game.declared_attackers_this_turn(player), 1);
        copy_token(&mut game, player, made[0].id);
        let all = tokens(&game, opponent);
        assert_eq!(all.len(), 3);
        assert!(!all[2].tapped && !all[2].attacking && !all[2].is_legendary());
        assert_eq!(all[2].copied_triggers, made[0].copied_triggers);
        assert!(game.observe(player).delayed_sacrifices.is_empty());
        game.remove_abilities_exact(
            &[made[1].reference],
            made[1].reference,
            player,
            AnimationDuration::Permanent,
        );
        own_step(&mut game, player, Step::EndCombat);
        assert_eq!(
            tokens(&game, opponent)
                .iter()
                .map(|row| row.id)
                .collect::<Vec<_>>(),
            [made[1].id]
        );
        assert!(game.on_battlefield(attacker) && game.on_battlefield(target));
    }
}

fn choose_cost(game: &mut Game, id: CardId) {
    let object = game.object_ref(id);
    act(game, Action::ChooseAdditionalCost { object });
}

fn select_cost_group(game: &mut Game, player: Player, source: CardId) {
    act(
        game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    if game.legal_actions().contains(&Action::BeginOrderedCosts) {
        act(game, Action::BeginOrderedCosts);
    }
    if matches!(game.state.pending, Pending::CastCosts { .. }) {
        let costs = game.observe(player).cast_costs.unwrap();
        let clause = costs
            .clauses
            .iter()
            .position(|row| row.clause == CastCostClause::Additional)
            .unwrap() as u16;
        act(game, Action::ChooseCastCost { clause });
    }
}

#[test]
fn inherited_attack_trigger_uses_the_pirate_and_vehicle_types_at_declaration() {
    let _rules = fixture_rules::activate(&[
        (named("Short Bow"), &BOOK),
        (named("Opt"), &super::spellbook::POLYMORPH),
    ]);
    let player = Player::P1;
    let mut game = scenario(player);
    let book = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let eye = put(&mut game, player, "Combat Courier", Zone::Battlefield);
    let donor = put(
        &mut game,
        player,
        "Fearless Swashbuckler",
        Zone::Battlefield,
    );
    let hand_model = put(
        &mut game,
        player.other(),
        "Prophetic Prism",
        Zone::Battlefield,
    );
    let copy_as_hand = |game: &mut Game, recipient| {
        let spell = put(game, player, "Opt", Zone::Hand);
        announce(
            game,
            spell,
            &[Target::Card(recipient), Target::Card(hand_model)],
        );
        pass_pair(game);
        assert_eq!(game.object_view(recipient).name, "Prophetic Prism");
    };
    copy_as_hand(&mut game, donor);
    select_cost_group(&mut game, player, book);
    choose_cost(&mut game, eye);
    choose_cost(&mut game, donor);
    while game.state.announcing.is_some() {
        choose(&mut game, |a| {
            matches!(a, Action::ChooseCastCost { .. } | Action::PayCosts { .. })
        });
    }
    drain(&mut game);
    assert_eq!(game.object_view(donor).zone, Zone::Exile);
    let created = tokens(&game, player);
    let [token] = created.as_slice() else {
        panic!("expected one token")
    };
    assert!(
        token
            .copied_triggers
            .as_ref()
            .unwrap()
            .templates()
            .iter()
            .any(|t| t.definition == named("Fearless Swashbuckler"))
    );

    let pirate = put(&mut game, player, "Fanatical Firebrand", Zone::Battlefield);
    let vehicle = put(&mut game, player, "Cultivator's Caravan", Zone::Battlefield);
    let crewer = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: vehicle,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    let object = game.object_ref(crewer);
    act(&mut game, Action::ChooseCrewer { object });
    act(&mut game, Action::FinishCrew);
    drain(&mut game);

    for attackers in [&[pirate][..], &[vehicle], &[pirate, vehicle]] {
        let mut combat = game.clone();
        combat.state.step = Step::Attackers;
        combat.state.pending = Pending::Attackers;
        for &card in attackers {
            act(&mut combat, Action::Attack { card });
        }
        act(&mut combat, Action::FinishAttackers);
        if attackers.len() == 1 {
            assert!(combat.state.stack.is_empty());
            continue;
        }
        let [trigger] = combat.state.stack.as_slice() else {
            panic!("expected one inherited trigger")
        };
        assert_eq!(trigger.source().unwrap().object, token.reference);
        let history = combat
            .observe(player.other())
            .declared_attack_history
            .unwrap();
        for (id, subtype) in [(pirate, "Pirate"), (vehicle, "Vehicle")] {
            let row = history
                .iter()
                .find(|row| row.object == combat.object_ref(id))
                .unwrap();
            assert!(row.subtypes.contains(&subtype));
        }

        // Change the Pirate into a noncreature in response. The inherited guard
        // still uses the characteristics recorded for the declaration.
        copy_as_hand(&mut combat, pirate);
        assert!(!combat.has_subtype(pirate, "Pirate"));
        let before = combat.state.players[player.index()].cards_drawn_this_turn;
        pass_pair(&mut combat);
        assert_eq!(
            combat.state.players[player.index()].cards_drawn_this_turn,
            before + 3
        );
        for _ in 0..2 {
            choose(&mut combat, |a| matches!(a, Action::Discard { .. }));
        }
        assert_eq!(combat.state.pending, Pending::Priority);
        assert!(combat.state.stack.is_empty());
    }
}

fn inherited_keyword_and_mana_triggers(game: &mut Game, player: Player, copies: &[ObjectView]) {
    let rows = copies[0].copied_triggers.as_ref().unwrap().templates();
    assert!(
        rows.iter()
            .any(|row| row.kind == CopiedTriggerKind::DecayedAttack)
    );
    assert!(
        rows.iter()
            .any(|row| matches!(row.kind, CopiedTriggerKind::TapMana { .. }))
    );
    let mut defender = game.clone();
    defender.state.active = player.other();
    assert!(defender.can_be_blocker(copies[0].id));
    assert!(!defender.keywords(copies[0].id).contains(Keywords::DECAYED));

    let forest = put(game, player, "Forest", Zone::Battlefield);
    game.state.players[player.index()].mana = [0; 6];
    let tap = Action::TapMana { card: forest };
    let save = game.snapshot();
    let i = game.legal_actions().iter().position(|a| *a == tap).unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), i).unwrap();
    act(game, tap.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.state.players[player.index()].mana, [2, 0, 0, 0, 1, 0]);
    indexed.restore(&save).unwrap();
    indexed.remove_abilities_exact(
        &[copies[0].reference],
        copies[0].reference,
        player,
        AnimationDuration::Permanent,
    );
    act(&mut indexed, tap);
    assert_eq!(
        indexed.state.players[player.index()].mana,
        [1, 0, 0, 0, 1, 0]
    );
    indexed.state.step = Step::Attackers;
    indexed.state.pending = Pending::Attackers;
    for copy in copies {
        indexed.state.objects[copy.id as usize].summoning_sick = false;
        act(&mut indexed, Action::Attack { card: copy.id });
    }
    act(&mut indexed, Action::FinishAttackers);
    assert_eq!(
        indexed
            .state
            .stack
            .iter()
            .filter(|item| item.kind == StackKind::DecayedAttack)
            .count(),
        1
    );
    drain(&mut indexed);
    own_step(&mut indexed, player, Step::EndCombat);
    assert!(indexed.on_battlefield(copies[0].id));
    assert!(!indexed.on_battlefield(copies[1].id));
}

#[test]
fn named_exile_cost_requires_both_roles_and_the_token_inherits_all_actual_exiled_card_triggers() {
    let _rules = fixture_rules::activate(&[
        (named("Short Bow"), &BOOK),
        (named("Combat Courier"), &EYE),
        (named("Prophetic Prism"), &HAND),
        (named("Hill Giant"), &IMPOSTOR),
        (named("Opt"), &COPY),
    ]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let book = put(&mut game, player, "Short Bow", Zone::Battlefield);
        let first_eye = put(&mut game, player, "Combat Courier", Zone::Battlefield);
        let eye = put(&mut game, player, "Combat Courier", Zone::Battlefield);
        let other_hand = put(&mut game, opponent, "Prophetic Prism", Zone::Battlefield);
        let activate = Action::AnnounceActivate {
            card: book,
            ability: 0,
            counter_payment: Counters::default(),
        };
        reject(&mut game, activate.clone());
        let impostor = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        game.apply_temporary_copy(
            game.object_ref(impostor),
            CopyRecipe::new(named("Prophetic Prism")),
            CopyDeadline::Permanent,
        );
        let mut intact = game.clone();
        let real_hand = put(&mut intact, player, "Prophetic Prism", Zone::Battlefield);
        for (game, hand, expected_gain) in [(&mut game, impostor, 9), (&mut intact, real_hand, 2)] {
            let mut tapped = game.clone();
            tapped.state.objects[book as usize].tapped = true;
            reject(&mut tapped, activate.clone());
            select_cost_group(game, player, book);
            for id in [book, other_hand] {
                let object = game.object_ref(id);
                reject(game, Action::ChooseAdditionalCost { object });
            }
            choose_cost(game, eye);
            for id in [eye, first_eye] {
                let object = game.object_ref(id);
                reject(game, Action::ChooseAdditionalCost { object });
            }
            let action = Action::ChooseAdditionalCost {
                object: game.object_ref(hand),
            };
            let idx = game
                .legal_actions()
                .iter()
                .position(|a| *a == action)
                .unwrap();
            let checkpoint = game.snapshot();
            let mut indexed = game.clone();
            indexed.apply_index(player, game.revision(), idx).unwrap();
            act(game, action.clone());
            assert_eq!(game.snapshot(), indexed.snapshot());
            indexed.restore(&checkpoint).unwrap();
            act(&mut indexed, action);
            assert_eq!(game.snapshot(), indexed.snapshot());
            while game.state.announcing.is_some() {
                if matches!(game.state.pending, Pending::PayCosts { .. }) {
                    pay(game);
                } else {
                    choose(game, |a| matches!(a, Action::ChooseCastCost { .. }));
                }
            }
            for id in [book, eye, hand] {
                assert_eq!(game.object_view(id).zone, Zone::Exile);
            }
            assert!(game.on_battlefield(first_eye) && game.on_battlefield(other_hand));
            assert!(tokens(game, opponent).is_empty());
            let mut stale = game.clone();
            stale.move_object(eye, Zone::Hand);
            stale.move_object(eye, Zone::Exile);
            drain(&mut stale);
            let stale_token = tokens(&stale, player).pop().unwrap();
            assert!(
                !stale_token
                    .copied_triggers
                    .unwrap()
                    .templates()
                    .iter()
                    .any(|t| t.definition == named("Combat Courier"))
            );
            drain(game);
            let token = tokens(game, opponent).pop().unwrap();
            let templates = token.copied_triggers.as_ref().unwrap().templates();
            assert!(templates.iter().any(|t| t.definition == named("Short Bow")));
            assert_eq!(
                templates
                    .iter()
                    .filter(|t| t.definition == named("Combat Courier"))
                    .count(),
                2
            );
            assert_eq!(
                templates
                    .iter()
                    .any(|t| t.definition == named("Hill Giant")),
                hand == impostor
            );
            assert_eq!(game.state.players[player.index()].life, 20 + expected_gain);
            game.move_object(first_eye, Zone::Graveyard);
            game.move_object(eye, Zone::Hand);
            copy_token(game, player, token.id);
            let copies = tokens(game, opponent);
            assert_eq!(copies.len(), 2);
            assert_eq!(copies[0].copied_triggers, copies[1].copied_triggers);
            assert_eq!(
                game.state.players[player.index()].life,
                20 + 2 * expected_gain
            );
            if hand != impostor {
                game.move_object(impostor, Zone::Graveyard);
            }
            own_step(game, player, Step::Upkeep);
            own_step(game, player, Step::BeginCombat);
            own_step(game, player, Step::End);
            let total = 20 + 2 * expected_gain + 6 + if hand == impostor { 0 } else { 10 } + 2;
            assert_eq!(game.state.players[player.index()].life, total);
            if hand == impostor {
                inherited_keyword_and_mana_triggers(game, player, &copies);
            }
        }
    }
}

const REGULATOR: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LoyaltyAbilityActivatedOfPlaneswalkerSubtype("Chandra"),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayMana {
                cost: ManaCost {
                    generic: 1,
                    colored: [0; 6],
                },
                skip: 1,
            },
            Instruction::CopyCapturedActivatedAbility,
        ],
    }],
    ..CardRules::EMPTY
};
const NEXT_COPY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CopyNextInstantSorceryOrLoyalty { ability: 0 }],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DelayedInstantSorceryOrLoyalty,
        targets: TargetPlan::NONE,
        program: &[Instruction::CopyCapturedSpellOrActivatedAbility { amount: 2 }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn paid_loyalty_copy_keeps_final_targets_and_x_after_countering_the_original() {
    const COUNTER_ABILITY: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::Ability)),
            &[Instruction::Counter],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (named("Short Bow"), &REGULATOR),
        (named("Negate"), &COUNTER_ABILITY),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let walker = put(
        &mut game,
        player,
        "Chandra, Hope's Beacon",
        Zone::Battlefield,
    );
    game.set_counters(walker, Counters::of(CounterKind::Loyalty, 5));
    put(&mut game, player, "Short Bow", Zone::Battlefield);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: walker,
            ability: 2,
            counter_payment: Counters::default(),
        },
    );
    act(&mut game, Action::ChooseSourceCounterAmount { amount: 2 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(opponent),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 3);
    let original = game.state.stack[0].id;
    assert_eq!(game.state.stack.len(), 2);

    if game.actor() != Some(opponent) {
        act(&mut game, Action::Pass);
    }
    let redirect = put(&mut game, opponent, "Bolt Bend", Zone::Hand);
    cast(&mut game, redirect, Some(Target::Stack(original)));
    pass_pair(&mut game);
    act(
        &mut game,
        Action::SetStackTarget {
            index: 0,
            target: Target::Player(player),
        },
    );
    act(&mut game, Action::FinishStackTargets);

    if game.actor() != Some(opponent) {
        act(&mut game, Action::Pass);
    }
    let counter = put(&mut game, opponent, "Negate", Zone::Hand);
    cast(&mut game, counter, Some(Target::Stack(original)));
    pass_pair(&mut game);
    assert_eq!(game.state.stack.len(), 1);
    pass_pair(&mut game);
    let mut declined = game.clone();
    act(&mut declined, Action::DeclineResolutionMana);
    drain(&mut declined);
    assert_eq!(declined.state.players[player.index()].life, 20);
    assert_eq!(declined.state.players[opponent.index()].life, 20);

    choose(&mut game, |action| {
        matches!(action, Action::PayResolutionMana { .. })
    });
    let copy = game.retarget_view().unwrap();
    assert_eq!(copy.original[0].target, Target::Player(player));
    assert_eq!(copy.item.loyalty_x, Some(2));
    assert!(copy.item.is_copy);
    act(
        &mut game,
        Action::SetStackTarget {
            index: 0,
            target: Target::Player(opponent),
        },
    );
    act(&mut game, Action::FinishStackTargets);
    drain(&mut game);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 3);
    assert_eq!(game.state.players[player.index()].life, 20);
    assert_eq!(game.state.players[opponent.index()].life, 18);
}

fn targeted_loyalty(game: &mut Game, walker: CardId, player: Player) {
    act(
        game,
        Action::AnnounceActivate {
            card: walker,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        game,
        Action::ChooseTarget {
            target: Target::Player(player),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    pay(game);
}

#[test]
fn next_spell_or_loyalty_callback_consumes_one_registration_for_two_independent_copies() {
    let _rules = fixture_rules::activate(&[(named("Opt"), &NEXT_COPY)]);
    for (player, spell_first) in [(Player::P0, true), (Player::P1, false)] {
        let opponent = player.other();
        let mut game = scenario(player);
        let walker = put(
            &mut game,
            player,
            "Chandra, Dressed to Kill",
            Zone::Battlefield,
        );
        game.set_counters(walker, Counters::of(CounterKind::Loyalty, 3));
        let next_copy = put(&mut game, player, "Opt", Zone::Hand);
        cast(&mut game, next_copy, None);
        drain(&mut game);
        let creature = put(&mut game, player, "Hill Giant", Zone::Hand);
        cast(&mut game, creature, None);
        drain(&mut game);
        assert_eq!(game.delayed_spell_copy_view().len(), 1);

        let shock = put(&mut game, player, "Shock", Zone::Hand);
        if spell_first {
            cast(&mut game, shock, Some(Target::Player(opponent)));
        } else {
            targeted_loyalty(&mut game, walker, opponent);
        }
        pass_pair(&mut game);
        let first = game.retarget_view().unwrap();
        assert_eq!(first.remaining_copies, 1);
        assert_eq!(first.original[0].target, Target::Player(opponent));
        act(
            &mut game,
            Action::SetStackTarget {
                index: 0,
                target: Target::Player(player),
            },
        );
        act(&mut game, Action::FinishStackTargets);
        let second = game.retarget_view().unwrap();
        assert_eq!(second.remaining_copies, 0);
        assert_eq!(second.original[0].target, Target::Player(opponent));
        assert_eq!(second.item.targets[0].target, Target::Player(opponent));
        act(&mut game, Action::FinishStackTargets);
        drain(&mut game);

        let amount = if spell_first { 2 } else { 1 };
        assert_eq!(game.state.players[player.index()].life, 20 - amount);
        assert_eq!(game.state.players[opponent.index()].life, 20 - 2 * amount);
        assert!(game.delayed_spell_copy_view().is_empty());
        if spell_first {
            targeted_loyalty(&mut game, walker, opponent);
        } else {
            cast(&mut game, shock, Some(Target::Player(opponent)));
        }
        drain(&mut game);
        assert_eq!(game.state.players[opponent.index()].life, 17 - amount);
        assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 4);
    }
}

#[test]
fn next_spell_or_loyalty_callback_expires_at_cleanup() {
    let _rules = fixture_rules::activate(&[(named("Opt"), &NEXT_COPY)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let next_copy = put(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, next_copy, None);
    drain(&mut game);
    assert_eq!(game.delayed_spell_copy_view().len(), 1);
    game.finish_cleanup();
    assert!(game.delayed_spell_copy_view().is_empty());
}
