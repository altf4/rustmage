pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Emblem,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Colors {
                filter: &CastFilter::InstantSorcery,
                mask: colors::RED,
            },
            ordinal: None,
        },
        &[Instruction::copy_spell(SpellCopyCount::Fixed(2))],
    )],
    ..CardRules::EMPTY
};
