pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 6),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Enters {
            relation: CastRelation::Any,
            other: false,
            predicate: EntryPredicate::kinds(LAND_KIND),
        },
        &[Instruction::create_tapped_tokens(
            Card::from_catalogue_id(6972),
            1,
        )],
    )],
    ..CardRules::EMPTY
};
