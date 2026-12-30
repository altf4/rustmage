pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::ManaValueMinimum {
                filter: &CastFilter::Any,
                minimum: 5,
            },
            ordinal: None,
        },
        &[Instruction::create_tokens(Card(5246), 1)],
    )],
    keywords: Keywords::REACH,
    ..CardRules::EMPTY
};
