pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersManaSpent {
            color: 1,
            minimum: 1,
        },
        targets: one(TargetRule::Creature),
        program: &[Instruction::ReturnToHand],
    }],
    ..CardRules::EMPTY
};
