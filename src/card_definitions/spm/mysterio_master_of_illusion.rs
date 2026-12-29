pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokensWithSourceDeparture {
                token: Card(5545),
                amount: AmountValue::Stat(StatValue::Count(CountFilter {
                    subtype: Some("Villain"),
                    cards_only: true,
                    ..CountFilter::controlled(0)
                })),
                ability: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::DelayedTargetEvent,
            targets: TargetPlan::NONE,
            program: &[Instruction::ExileDelayedCreatedTokens],
        },
    ],
    ..CardRules::EMPTY
};
