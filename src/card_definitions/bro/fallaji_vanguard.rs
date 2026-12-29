pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FIRST_STRIKE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SELF_OR_YOUR_CREATURE_ENTERS,
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::grow(Subject::Targets, 2, 0)],
    }],
    ..CardRules::EMPTY
};
