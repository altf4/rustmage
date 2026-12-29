pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_UPKEEP,
        targets: one(TargetRule::OTHER_CREATURE),
        program: &[Instruction::grow(Subject::Targets, -1, -1)],
    }],
    ..CardRules::EMPTY
};
