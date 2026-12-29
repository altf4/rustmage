// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::LandEnteredAndPrimeLandCount,
            event: &TriggerCondition::YOUR_END_STEP,
        },
        &[Instruction::CreateTokensThenCounters {
            token: Card::from_catalogue_id(5679),
            amount: 1,
            kind: CounterKind::PlusOne,
            counters: AmountValue::Stat(StatValue::CONTROLLER_LANDS),
        }],
    )],
    ..CardRules::EMPTY
};
