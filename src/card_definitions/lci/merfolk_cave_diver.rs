pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CreatureExploresYou,
        &[
            Instruction::grow(Subject::Source, 1, 0),
            Instruction::cannot_be_blocked(Subject::Source),
        ],
    )],
    ..CardRules::EMPTY
};
