pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Targeted {
                filter: &CastFilter::Subtype("Aura"),
                target: CastTarget::Source,
            },
            ordinal: None,
        },
        &[Instruction::create_tokens(Card(5271), 1)],
    )],
    ..CardRules::EMPTY
};
