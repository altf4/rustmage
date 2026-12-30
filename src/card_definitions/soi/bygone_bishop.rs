pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            filter: CastFilter::ManaValueMaximum {
                filter: &CastFilter::Creature,
                maximum: 3,
            },
            relation: CastRelation::You,
            ordinal: None,
        },
        &[Instruction::investigate(Card::from_catalogue_id(5296), 1)],
    )],
    ..CardRules::EMPTY
};
