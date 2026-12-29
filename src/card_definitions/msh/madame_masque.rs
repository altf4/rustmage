pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::connive(Subject::Source, 1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::CardDrawn {
                relation: CastRelation::You,
                ordinal: Some(2),
            },
            &[Instruction::create_tokens(Card(5312), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
