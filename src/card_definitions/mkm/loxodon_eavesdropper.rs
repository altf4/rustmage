pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(Card(5296), 1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::CardDrawn {
                relation: CastRelation::You,
                ordinal: Some(2),
            },
            &[
                Instruction::grow(Subject::Source, 1, 1),
                Instruction::GrantKeywords {
                    subject: Subject::Source,
                    keywords: Keywords::VIGILANCE,
                },
            ],
        ),
    ],
    ..CardRules::EMPTY
};
