const BOOST: ScalingModifier =
    ScalingModifier::source(StatValue::SourceCounters(CounterKind::Oil), 1, 1);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(BOOST)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OtherCreatureEntersYouIfGreaterStats,
        targets: TargetPlan::NONE,
        program: &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Oil,
            1,
        )],
    }],
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::FixedCounters(&[(CounterKind::Oil, 1)]),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
