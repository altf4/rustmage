pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            token: Card(6677),
            amount: 1,
            tapped: false,
        }],
    }],
    extras: &CardExtras {
        toxic: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
