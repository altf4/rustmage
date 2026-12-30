pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        &[
            Instruction::may_discard(1, 1),
            Instruction::grow(Subject::Source, 3, 0),
        ],
    )],
    ..CardRules::EMPTY
};
