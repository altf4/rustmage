pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ManaSpent {
            minimum: 0,
            increment: false,
            event: &TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Noncreature,
                ordinal: None,
            },
        },
        &[
            Instruction::Grow {
                subject: Subject::Source,
                amount: AmountValue::ManaSpent,
                power: 1,
                toughness: 0,
            },
            Instruction::IfManaSpent {
                minimum: Some(4),
                maximum: None,
                skip: 1,
            },
            Instruction::draw(1),
        ],
    )],
    ..CardRules::EMPTY
};
