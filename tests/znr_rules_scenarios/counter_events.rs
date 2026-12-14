//! Actual counter amounts, graveyard recipient events, and spell target acquisition.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const INSECT: Card = Card::from_catalogue_id(5249);
const PERMANENT: TargetSpec = TargetSpec::one(TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 0,
    relation: -1,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
});
const CREATURE: TargetSpec = TargetSpec::one(TargetRule::Creature);
const PLUS_SPELL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(PERMANENT),
        &[Instruction::PutCounters {
            subject: Subject::Targets,
            kind: CounterKind::PlusOne,
            amount: 2,
        }],
    ),
    ..CardRules::EMPTY
};
const CHARGE_SPELL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(PERMANENT),
        &[Instruction::PutCounters {
            subject: Subject::Targets,
            kind: CounterKind::Charge,
            amount: 1,
        }],
    ),
    ..CardRules::EMPTY
};
const COUNT_END_STEP: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokensScaled {
            token: INSECT,
            amount: AmountValue::PlusOneCountersPutOnControlledCreaturesThisTurn,
            tapped: false,
        }],
    }],
    ..CardRules::EMPTY
};
const ENTER_MARKED: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    enters: InitialCounters {
        plus_one: 2,
        ..CardRules::EMPTY.enters
    },
    ..CardRules::EMPTY
};
const GRAVEYARD_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::ControlledCreatureCounterPlaced(CounterKind::PlusOne),
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayIfSourceInZone {
                zone: TargetZone::Graveyard,
                skip: 1,
            },
            Instruction::PutSourceOnLibraryTop {
                origin: TargetZone::Graveyard,
            },
        ],
    }],
    ..CardRules::EMPTY
};
const OTHER_MARKED_DEATH: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                kinds: 1,
                relation: CastRelation::You,
                subject: DepartureSubject::Other,
                destinations: &[Zone::Graveyard],
                counters: DepartureCounters::Kind(CounterKind::PlusOne),
                ..DepartureRule::ANY
            }),
            targets: TargetPlan::NONE,
            program: &[Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::PlusOne,
                amount: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateSizedToken {
                token: INSECT,
                size: AmountValue::SourceCounterQuantity(CounterKind::PlusOne),
            }],
        },
    ],
    ..CardRules::EMPTY
};
const TARGET_OBSERVER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OpponentSpellTargetsControlledCreatureWithCounter(
            CounterKind::PlusOne,
        ),
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            token: INSECT,
            amount: 1,
            tapped: false,
        }],
    }],
    ..CardRules::EMPTY
};
const THREE_TARGETS: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::Groups(&[CREATURE, CREATURE, CREATURE]), &[]),
    ..CardRules::EMPTY
};
const ABILITY_TARGET: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost::ZERO,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        targets: TargetPlan::Single(CREATURE),
        program: &[],
        cycling: false,
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn resolve_top(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn resolve_counter_spell(game: &mut Game, player: Player, spell: Card, target: CardId) {
    if game.actor() != Some(player) {
        act(game, Action::Pass);
    }
    assert_eq!(game.actor(), Some(player));
    let spell = spawn(game, player, spell, Zone::Hand);
    cast(game, spell, Some(Target::Card(target)));
    resolve_top(game);
}

fn queued_from(game: &Game, source: CardId) -> usize {
    game.state
        .stack
        .iter()
        .chain(&game.state.ordering_triggers)
        .chain(&game.state.pending_triggers)
        .filter(|item| item.source.is_some_and(|origin| origin.id == source))
        .count()
}

fn order_triggers(game: &mut Game) {
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(game, |action| matches!(action, Action::PutTrigger { .. }));
    }
}

fn insect_ids(game: &Game, player: Player) -> Vec<CardId> {
    game.observe(player)
        .objects
        .iter()
        .filter(|object| {
            object.card == INSECT && object.controller == player && object.zone == Zone::Battlefield
        })
        .map(|object| object.id)
        .collect()
}

#[test]
fn end_step_counts_actual_controlled_creature_placements_even_after_departures() {
    let observer = named("Impact Tremors");
    let entering = named("Bear Cub");
    let _rules = fixture_rules::activate(&[
        (observer, &COUNT_END_STEP),
        (entering, &ENTER_MARKED),
        (Card::Shock, &PLUS_SPELL),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let own = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    let enemy = spawn(&mut game, opponent, Card::GrizzlyBears, Zone::Battlefield);
    let noncreature = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let doubler = put(&mut game, player, "Doubling Season", Zone::Battlefield);

    resolve_counter_spell(&mut game, player, Card::Shock, own);
    assert_eq!(game.counter_count(own, CounterKind::PlusOne), 4);
    game.move_object(doubler, Zone::Graveyard);
    resolve_counter_spell(&mut game, player, Card::Shock, enemy);
    resolve_counter_spell(&mut game, opponent, Card::Shock, own);
    resolve_counter_spell(&mut game, player, Card::Shock, noncreature);
    for (id, amount) in [(own, 6), (enemy, 2), (noncreature, 2)] {
        assert_eq!(game.counter_count(id, CounterKind::PlusOne), amount);
    }

    let entrant = spawn(&mut game, player, entering, Zone::Hand);
    cast(&mut game, entrant, None);
    settle(&mut game);
    assert_eq!(game.counter_count(entrant, CounterKind::PlusOne), 2);

    let exact = game.object_ref(own);
    let frozen = game.create_counter_placements(
        vec![(exact, Counters::of(CounterKind::PlusOne, 3))],
        Some(player),
    );
    assert!(game.apply_frozen_mana_counter_placements(exact, player, &frozen));
    assert_eq!(game.counter_count(own, CounterKind::PlusOne), 9);

    game.record_control(game.object_ref(own), opponent, None);
    game.move_object(own, Zone::Graveyard);
    game.move_object(entrant, Zone::Exile);
    let observer = spawn(&mut game, player, observer, Zone::Battlefield);
    game.begin_step(Step::End);
    game.give_priority();
    game.prepare_triggers();
    assert_eq!(queued_from(&game, observer), 1);
    let remaining = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    resolve_counter_spell(&mut game, player, Card::Shock, remaining);
    settle(&mut game);
    assert_eq!(insect_ids(&game, player).len(), 11);

    game.begin_turn();
    assert_eq!(
        game.plus_one_counters_put_on_controlled_creatures(player),
        0
    );
    game.begin_step(Step::End);
    game.give_priority();
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(insect_ids(&game, player).len(), 11);
}

#[test]
fn graveyard_observer_sees_either_placer_and_requires_its_exact_incarnation() {
    let source_definition = named("Burglar Rat");
    let entering = named("Bear Cub");
    let charge_spell = named("Opt");
    let _rules = fixture_rules::activate(&[
        (source_definition, &GRAVEYARD_OBSERVER),
        (entering, &ENTER_MARKED),
        (Card::Shock, &PLUS_SPELL),
        (charge_spell, &CHARGE_SPELL),
    ]);
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(opponent);
    let source = spawn(&mut game, player, source_definition, Zone::Graveyard);
    let ally = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    let enemy = spawn(&mut game, opponent, Card::GrizzlyBears, Zone::Battlefield);
    let artifact = put(&mut game, player, "Short Bow", Zone::Battlefield);
    for (spell, recipient) in [
        (Card::Shock, enemy),
        (Card::Shock, artifact),
        (charge_spell, ally),
    ] {
        resolve_counter_spell(&mut game, opponent, spell, recipient);
        assert_eq!(queued_from(&game, source), 0);
    }

    let mut entered = game.clone();
    let entrant = spawn(&mut entered, player, entering, Zone::Exile);
    let movement = entered.entry_move(entrant, Zone::Battlefield, false);
    entered.stage_entries(vec![movement], None);
    entered.advance_entries();
    entered.prepare_triggers();
    assert_eq!(entered.counter_count(entrant, CounterKind::PlusOne), 2);
    assert_eq!(queued_from(&entered, source), 1);

    resolve_counter_spell(&mut game, opponent, Card::Shock, ally);
    assert_eq!(game.counter_count(ally, CounterKind::PlusOne), 2);
    assert_eq!(queued_from(&game, source), 1);
    let mut stale = game.clone();
    stale.move_object(source, Zone::Exile);
    stale.move_object(source, Zone::Graveyard);
    assert_ne!(stale.object_ref(source), game.object_ref(source));
    settle(&mut stale);
    assert_eq!(stale.object_view(source).zone, Zone::Graveyard);

    resolve_top(&mut game);
    assert!(
        matches!(game.state.pending, Pending::EffectOptional { player: who, .. } if who == player)
    );
    let before = game.snapshot();
    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    assert_eq!(declined.object_view(source).zone, Zone::Graveyard);
    let mut indexed = game.clone();
    let accepted = Action::ChooseOptional { accept: true };
    let index = indexed
        .legal_actions()
        .iter()
        .position(|action| action == &accepted)
        .unwrap();
    assert_eq!(
        indexed.apply_index(opponent, indexed.revision(), index),
        Err(Error::WrongActor)
    );
    assert_eq!(indexed.snapshot(), before);
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, accepted);
    assert_eq!(indexed.snapshot(), game.snapshot());
    assert_eq!(game.object_view(source).zone, Zone::Library);
    assert_eq!(
        game.state.players[player.index()].library.last(),
        Some(&source)
    );
    assert!(!game.state.counter_sources.contains(&source));
    indexed.restore(&before).unwrap();
    assert_eq!(indexed.snapshot(), before);
}

#[test]
fn other_creature_death_filter_leaves_self_to_its_sized_token_trigger() {
    let source_definition = Card::GrizzlyBears;
    let _rules = fixture_rules::activate(&[(source_definition, &OTHER_MARKED_DEATH)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, source_definition, Zone::Battlefield);
    let marked = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let unmarked = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let other_player = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    for (id, amount) in [(source, 3), (marked, 2), (other_player, 2)] {
        game.add_counter(id, CounterKind::PlusOne, amount);
    }

    let mut surviving = game.clone();
    for (id, expected) in [(unmarked, 3), (other_player, 3), (marked, 4)] {
        let spell = put(&mut surviving, player, "Murder", Zone::Hand);
        cast(&mut surviving, spell, Some(Target::Card(id)));
        settle(&mut surviving);
        assert_eq!(
            surviving.counter_count(source, CounterKind::PlusOne),
            expected
        );
    }

    let spell = put(&mut game, player, "Day of Judgment", Zone::Hand);
    cast(&mut game, spell, None);
    resolve_top(&mut game);
    assert_eq!(queued_from(&game, source), 2);
    order_triggers(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    let tokens = insect_ids(&game, player);
    assert_eq!(tokens.len(), 1);
    assert_eq!(stats(&game, tokens[0]), (3, 3));
    assert_eq!(game.counter_count(tokens[0], CounterKind::PlusOne), 0);
}

#[test]
fn opposing_spells_trigger_per_distinct_marked_creature_target() {
    let observer_definition = named("Impact Tremors");
    let spell_definition = named("Opt");
    let ability_definition = named("Short Bow");
    let _rules = fixture_rules::activate(&[
        (observer_definition, &TARGET_OBSERVER),
        (spell_definition, &THREE_TARGETS),
        (ability_definition, &ABILITY_TARGET),
    ]);
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(opponent);
    let source = spawn(&mut game, player, observer_definition, Zone::Battlefield);
    let first = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    let second = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    let unmarked = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    for target in [first, second] {
        game.add_counter(target, CounterKind::PlusOne, 1);
    }

    let no_counter_spell = spawn(&mut game, opponent, spell_definition, Zone::Hand);
    announce(&mut game, no_counter_spell, &[Target::Card(unmarked); 3]);
    assert_eq!(queued_from(&game, source), 0);
    settle(&mut game);

    let ability = spawn(&mut game, opponent, ability_definition, Zone::Battlefield);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: ability,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(first),
        },
    );
    pay(&mut game);
    assert_eq!(queued_from(&game, source), 0);
    settle(&mut game);

    let mut own_spell = game.clone();
    act(&mut own_spell, Action::Pass);
    let spell = spawn(&mut own_spell, player, spell_definition, Zone::Hand);
    announce(&mut own_spell, spell, &[Target::Card(first); 3]);
    assert_eq!(queued_from(&own_spell, source), 0);

    let spell = spawn(&mut game, opponent, spell_definition, Zone::Hand);
    announce(
        &mut game,
        spell,
        &[
            Target::Card(first),
            Target::Card(second),
            Target::Card(first),
        ],
    );
    assert_eq!(queued_from(&game, source), 2);
    game.pay_counters(first, &Counters::of(CounterKind::PlusOne, 1));
    order_triggers(&mut game);
    settle(&mut game);
    assert_eq!(insect_ids(&game, player).len(), 2);
}
