pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    extras: &CardExtras {
        warp: Some(&WarpSpec {
            alternatives: &[ManaCost::BLUE, ManaCost::RED],
            ..WarpSpec::fixed(ManaCost::BLUE)
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Artifact,
            ordinal: None,
        },
        &[Instruction::create_tokens(Card(5537), 1)],
    )],
    ..CardRules::EMPTY
};
