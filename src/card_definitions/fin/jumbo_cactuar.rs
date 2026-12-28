pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 7),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::grow(Subject::Source, 9999, 0)],
    }],
    ..CardRules::EMPTY
};
