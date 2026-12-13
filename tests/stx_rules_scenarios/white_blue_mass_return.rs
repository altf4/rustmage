use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const RETURN: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1 | 64,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            min: 0,
            max: usize::MAX,
        }),
        &[
            Instruction::ExileTargetsRemember,
            Instruction::ScheduleStepWithExiledResult {
                step: TriggerStep::End,
                relation: CastRelation::Any,
                ability: 0,
            },
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ReturnDelayedExiledPermanentsToOwnersWithTypeCounters(&[
                TypeEntryCounter {
                    kinds: 1,
                    kind: CounterKind::PlusOne,
                    amount: 1,
                },
                TypeEntryCounter {
                    kinds: 64,
                    kind: CounterKind::Loyalty,
                    amount: 1,
                },
            ]),
        ],
    }],
    ..CardRules::EMPTY
};
const DUAL: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::SourceAdditionalCardTypes(64)],
    }],
    extras: &CardExtras {
        starting_loyalty: 2,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::When {
            event: &TriggerCondition::SelfEnters,
            guard: StepGuard::Expression {
                value: StatValue::SourceCounters(CounterKind::PlusOne),
                minimum: Some(1),
                maximum: None,
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 3)],
    }],
    ..CardRules::EMPTY
};

fn pass_to_end_trigger(game: &mut Game) {
    assert_eq!(game.state.step, Step::Main2);
    act(game, Action::Pass);
    act(game, Action::Pass);
    assert_eq!(game.state.step, Step::End);
    assert_eq!(game.state.stack.len(), 1);
    assert!(matches!(
        game.state.stack[0].kind,
        StackKind::TriggeredAbility { .. }
    ));
}

#[test]
fn return_uses_each_entering_type_owner_and_replacement_before_entry_triggers() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &RETURN), (Card::HillGiant, &DUAL)]);
    let p = Player::P1;
    let mut game = scenario(p);
    game.state.step = Step::Main2;
    put(&mut game, p, "Doubling Season", Zone::Battlefield);
    let dual = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    game.set_counters(dual, Counters::of(CounterKind::Loyalty, 2));
    let walker = put(
        &mut game,
        p.other(),
        "Karn, Living Legacy",
        Zone::Battlefield,
    );
    game.set_counters(walker, Counters::of(CounterKind::Loyalty, 4));
    game.record_control(game.object_ref(walker), p, None);
    let bear = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    let artifact = put(&mut game, p, "Buried Treasure", Zone::Battlefield);
    game.apply_temporary_copy(
        game.object_ref(artifact),
        CopyRecipe::new(Card::GrizzlyBears),
        CopyDeadline::EndOfTurn,
    );
    let spell = spawn(&mut game, p, Card::Shock, Zone::Hand);
    let ids = [dual, walker, bear, artifact];
    let previous = ids.map(|id| game.object_ref(id));
    announce(&mut game, spell, &ids.map(Target::Card));
    settle(&mut game);
    for id in ids {
        assert_eq!(game.object_view(id).zone, Zone::Exile);
    }
    let exiled = game.snapshot();
    let life = game.state.players[p.index()].life;
    pass_to_end_trigger(&mut game);
    act(&mut game, Action::Pass);
    let pending = game.snapshot();
    let at = game
        .legal_actions()
        .iter()
        .position(|a| *a == Action::Pass)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(indexed.actor().unwrap(), indexed.revision(), at)
        .unwrap();
    act(&mut game, Action::Pass);
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&pending).unwrap();
    assert!(
        ids.iter()
            .all(|&id| indexed.object_view(id).zone == Zone::Exile)
    );
    settle(&mut game);
    for (id, old) in ids.into_iter().zip(previous) {
        assert_eq!(game.object_view(id).zone, Zone::Battlefield);
        assert_ne!(game.object_ref(id), old);
    }
    assert_eq!(game.object_view(dual).kinds & (1 | 64), 1 | 64);
    assert_eq!(game.counter_count(dual, CounterKind::PlusOne), 2);
    assert_eq!(game.counter_count(dual, CounterKind::Loyalty), 6);
    assert_eq!(game.object_view(walker).controller, p.other());
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 5);
    assert_eq!(game.counter_count(walker, CounterKind::PlusOne), 0);
    assert_eq!(game.counter_count(bear, CounterKind::PlusOne), 2);
    assert_eq!(game.counter_count(bear, CounterKind::Loyalty), 0);
    assert_eq!(game.counter_count(artifact, CounterKind::PlusOne), 0);
    assert_eq!(game.state.players[p.index()].life, life + 3);

    indexed.restore(&exiled).unwrap();
    indexed.grant_exile_play_permission(p, indexed.object_ref(bear), false);
    act(&mut indexed, Action::AnnounceExile { card: bear });
    pay(&mut indexed);
    settle(&mut indexed);
    let already_returned = indexed.object_ref(bear);
    pass_to_end_trigger(&mut indexed);
    settle(&mut indexed);
    assert_eq!(indexed.object_ref(bear), already_returned);
    assert_eq!(indexed.counter_count(bear, CounterKind::PlusOne), 0);
    assert_eq!(indexed.counter_count(dual, CounterKind::PlusOne), 2);
}

#[test]
fn zero_targets_still_produces_a_single_next_end_step_trigger() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &RETURN)]);
    let p = Player::P0;
    let mut game = scenario(p);
    game.state.step = Step::Main2;
    let bear = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    let original = game.object_ref(bear);
    let spell = spawn(&mut game, p, Card::Shock, Zone::Hand);
    announce(&mut game, spell, &[]);
    settle(&mut game);
    pass_to_end_trigger(&mut game);
    settle(&mut game);
    assert_eq!(game.object_ref(bear), original);
    assert_eq!(game.counter_count(bear, CounterKind::PlusOne), 0);
}
