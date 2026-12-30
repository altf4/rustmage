pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::ManaValueMinimum {
                filter: &CastFilter::CreatureSubtype("Eldrazi"),
                minimum: 7,
            },
            ordinal: None,
        },
        &[Instruction::draw(2)],
    )],
    ..CardRules::EMPTY
};
