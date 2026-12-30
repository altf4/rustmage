pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::damage(3)],
    }],
    ..CardRules::EMPTY
};
