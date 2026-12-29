pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Subtype("Villain"),
            ordinal: None,
        },
        &[Instruction::create_tokens(Card(5312), 1)],
    )],
    ..CardRules::EMPTY
};
