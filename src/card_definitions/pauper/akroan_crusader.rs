pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Targeted {
                filter: &CastFilter::Any,
                target: CastTarget::Source,
            },
            ordinal: None,
        },
        &[Instruction::create_tokens(Card(16003), 1)],
    )],
    ..CardRules::EMPTY
};
