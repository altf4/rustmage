pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::CreateTokens {
                token: Card(5310),
                amount: 3,
                tapped: false,
            },
            Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(3)),
        ],
    }],
    ..CardRules::EMPTY
};
