pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    deck_limit: None,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Creature,
            ordinal: None,
        },
        &[
            Instruction::may(1),
            Instruction::search(SearchSpec::to_battlefield(SearchFilter::Creature, 1, false)),
        ],
    )],
    ..CardRules::EMPTY
};
