pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::DEFENDER
        .union(Keywords::FLYING)
        .union(Keywords::VIGILANCE),
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttackWithoutDefenderWhen(
            StepGuard::at_least(StatValue::SourceCounters(CounterKind::Judgment), 3),
        )],
    }],
    extras: &CardExtras {
        transforming_double_face: true,
        disturb_cost: Some(ManaCost {
            generic: 5,
            colored: [2, 0, 0, 0, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::at_most(StatValue::SourceCounters(CounterKind::Judgment), 2),
            event: &TriggerCondition::YOUR_UPKEEP,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Judgment,
            1,
        )],
    }],
    ..CardRules::EMPTY
};
