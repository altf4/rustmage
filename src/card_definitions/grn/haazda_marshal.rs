pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksWithAtLeastOtherCreatures(2),
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            token: Card(6078),
            amount: 1,
            tapped: false,
        }],
    }],
    ..CardRules::EMPTY
};
