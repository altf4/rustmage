pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Colors {
                filter: &CastFilter::Any,
                mask: colors::BLUE | colors::BLACK | colors::RED,
            },
            ordinal: None,
        },
        &[Instruction::gain_life(1)],
    )],
    ..CardRules::EMPTY
};
