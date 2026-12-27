pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersManaSpent {
            color: 3,
            minimum: 1,
        },
        targets: one(TargetRule::Any),
        program: &[Instruction::Damage(2)],
    }],
    ..CardRules::EMPTY
};
