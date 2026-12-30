pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::HASTE,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::at_most(
                    StatValue::SourceCounters(CounterKind::Indestructible),
                    0,
                ),
                event: &TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
            },
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::Indestructible,
                1,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::CombatDamageToController,
            &[Instruction::RemoveCountersOfKind {
                subject: Subject::Source,
                kind: CounterKind::Indestructible,
                amount: AmountValue::Fixed(1),
            }],
        ),
    ],
    ..CardRules::EMPTY
};
