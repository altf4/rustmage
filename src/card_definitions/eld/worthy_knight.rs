pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Subtype("Knight"),
            ordinal: None,
        },
        &[Instruction::create_tokens(Card::from_catalogue_id(5254), 1)],
    )],
    ..CardRules::EMPTY
};
