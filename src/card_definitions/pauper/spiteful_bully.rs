pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_UPKEEP,
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::damage(3)],
    }],
    ..CardRules::EMPTY
};
