pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    deck_limit: None,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            filter: CastFilter::Any,
            relation: CastRelation::Opponent,
            ordinal: Some(1),
        },
        &[Instruction::CounterRelated],
    )],
    ..CardRules::EMPTY
};
