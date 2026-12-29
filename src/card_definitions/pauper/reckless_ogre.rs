pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksAlone,
        &[Instruction::grow(Subject::Source, 3, 0)],
    )],
    ..CardRules::EMPTY
};
