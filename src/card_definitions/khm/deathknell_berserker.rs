pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDiesWithPowerAtLeast(3),
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            token: Card::from_catalogue_id(9298),
            amount: 1,
            tapped: false,
        }],
    }],
    ..CardRules::EMPTY
};
