pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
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
        &[Instruction::Grow {
            subject: Subject::Source,
            amount: AmountValue::ManaSpent,
            power: 1,
            toughness: 0,
        }],
    )],
    keywords: Keywords::TRAMPLE,
    ..CardRules::EMPTY
};
