pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ManaSpent {
            minimum: 0,
            increment: false,
            event: &TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::InstantSorcery,
                ordinal: None,
            },
        },
        &[
            Instruction::grow(Subject::Source, 1, 1),
            Instruction::IfManaSpent {
                minimum: Some(5),
                maximum: None,
                skip: 1,
            },
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::DOUBLE_STRIKE,
            },
        ],
    )],
    ..CardRules::EMPTY
};
