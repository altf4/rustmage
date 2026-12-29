pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::your_permanent(16)),
        program: &[Instruction::AnimateTargetsWhileSourceRemains {
            artifact: true,
            base: (5, 5),
        }],
    }],
    ..CardRules::EMPTY
};
