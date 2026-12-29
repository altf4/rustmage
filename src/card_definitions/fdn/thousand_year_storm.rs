pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::InstantSorcery,
            ordinal: None,
        },
        &[Instruction::copy_spell(
            SpellCopyCount::EarlierInstantsAndSorceries,
        )],
    )],
    ..CardRules::EMPTY
};
