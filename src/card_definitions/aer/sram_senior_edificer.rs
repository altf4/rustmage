pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::AnyOf(&[
                CastFilter::Subtype("Aura"),
                CastFilter::Subtype("Equipment"),
                CastFilter::Subtype("Vehicle"),
            ]),
            ordinal: None,
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
