pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[
        TriggeredAbility::attacks(&[Instruction::connive(Subject::Source, 1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::CardDrawn {
                relation: CastRelation::You,
                ordinal: Some(2),
            },
            &[Instruction::lose_and_gain_life(1)],
        ),
    ],
    ..CardRules::EMPTY
};
