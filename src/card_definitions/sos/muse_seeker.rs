pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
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
            Instruction::IfManaSpent {
                minimum: None,
                maximum: Some(4),
                skip: 2,
            },
            Instruction::draw(1),
            Instruction::discard(1),
            Instruction::IfManaSpent {
                minimum: Some(5),
                maximum: None,
                skip: 1,
            },
            Instruction::draw(1),
        ],
    )],
    ..CardRules::EMPTY
};
