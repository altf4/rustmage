pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 8),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::InstantSorcery,
            ordinal: None,
        },
        &[Instruction::Grow {
            subject: Subject::Source,
            amount: AmountValue::CastSpellManaValue,
            power: 1,
            toughness: 0,
        }],
    )],
    ..CardRules::EMPTY
};
