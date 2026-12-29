pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[
        TriggeredAbility::attacks(&[
            Instruction::may(2),
            Instruction::grow(Subject::Source, 4, 0),
            Instruction::schedule_next(TriggerStep::End, 1),
        ]),
        TriggeredAbility::untargeted(TriggerCondition::Reflexive, &[Instruction::SacrificeSource]),
    ],
    ..CardRules::EMPTY
};
