pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::grow(Subject::Targets, -1, -1)],
    }],
    ..CardRules::EMPTY
};
