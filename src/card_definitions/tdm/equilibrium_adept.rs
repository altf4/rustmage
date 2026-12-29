pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::exile_and_play_through_next_turn(1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Any,
                ordinal: Some(2),
            },
            &[Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::DOUBLE_STRIKE,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
