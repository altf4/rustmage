pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FIRST_STRIKE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Cycled {
            first_each_turn: false,
        },
        &[Instruction::grow(Subject::Source, 2, 0)],
    )],
    ..CardRules::EMPTY
};
