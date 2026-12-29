pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::other_enters_you(EntryPredicate::CreaturePowerAtMost(2)),
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::grow(Subject::Targets, 1, 1)],
    }],
    ..CardRules::EMPTY
};
