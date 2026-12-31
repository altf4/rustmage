pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    deck_limit: None,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CardDrawn {
            relation: CastRelation::Any,
            ordinal: None,
        },
        &[Instruction::lose_life(2)],
    )],
    ..CardRules::EMPTY
};
