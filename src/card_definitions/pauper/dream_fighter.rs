pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBlocksOrBecomesBlockedByCreature,
        &[
            Instruction::PhaseOut(Subject::Source),
            Instruction::PhaseOut(Subject::Entering),
        ],
    )],
    ..CardRules::EMPTY
};
