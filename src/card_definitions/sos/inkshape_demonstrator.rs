pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[
        TriggeredAbility::ward::<2>(),
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Targeted {
                    filter: &CastFilter::InstantSorcery,
                    target: CastTarget::Creature(CastRelation::Any),
                },
                ordinal: None,
            },
            &[
                Instruction::grow(Subject::Source, 1, 0),
                Instruction::GrantKeywords {
                    subject: Subject::Source,
                    keywords: Keywords::LIFELINK,
                },
            ],
        ),
    ],
    ..CardRules::EMPTY
};
