// Directly authored from the complete pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::ward::<2>(),
        TriggeredAbility::INCREMENT,
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::SourceReceivedCounterThisTurn,
                event: &TriggerCondition::EACH_END_STEP,
            },
            &[Instruction::CreateTokensWithCounters {
                token: Card::SosFractalToken,
                amount: 1,
                kind: CounterKind::PlusOne,
                counters: AmountValue::Fixed(3),
            }],
        ),
    ],
    ..CardRules::EMPTY
};
