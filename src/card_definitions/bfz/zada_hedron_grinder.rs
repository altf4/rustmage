pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::OnlyTargeted {
                filter: &CastFilter::InstantSorcery,
                target: CastTarget::Source,
            },
            ordinal: None,
        },
        &[Instruction::CopyCastSpellToEachOtherCreatureYouControl],
    )],
    ..CardRules::EMPTY
};
