pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::other_enters_you(EntryPredicate::CreaturePowerAtMost(2)),
        &[Instruction::grow(Subject::Source, 2, 0)],
    )],
    ..CardRules::EMPTY
};
