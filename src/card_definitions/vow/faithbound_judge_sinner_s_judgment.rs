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
        disturb_cost: Some(ManaCost::with_symbols(5, &[ChoiceColor::White; 2])),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_most(StatValue::SourceCounters(CounterKind::Judgment), 2),
            event: &TriggerCondition::YOUR_UPKEEP,
        },
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Judgment,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
