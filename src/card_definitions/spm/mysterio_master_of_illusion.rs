pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::CreateTokensWithSourceDeparture {
            token: Card(5545),
            amount: AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Villain"),
                cards_only: true,
                ..CountFilter::controlled(0)
            })),
            ability: 1,
        }]),
        TriggeredAbility::untargeted(
            TriggerCondition::DelayedTargetEvent,
            &[Instruction::ExileDelayedCreatedTokens],
        ),
    ],
    ..CardRules::EMPTY
};
