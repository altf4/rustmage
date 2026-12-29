pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::InstantSorcery,
            ordinal: None,
        },
        &[Instruction::modal(&[
            SpellMode::untargeted(
                "This creature gets +1/+1 until end of turn.",
                &[Instruction::grow(Subject::Source, 1, 1)],
            ),
            SpellMode::untargeted(
                "Exile this creature. Return it to the battlefield under its owner's control at the beginning of the next end step.",
                &[Instruction::BlinkSourceUntilEndStep],
            ),
            SpellMode::untargeted("Scry 1.", &[Instruction::scry(1)]),
        ])],
    )],
    ..CardRules::EMPTY
};
