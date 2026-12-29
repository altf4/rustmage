pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::PROWESS,
        TriggeredAbility::untargeted(
            TriggerCondition::CastFromHand(&TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::MulticoloredInstantSorcery,
                ordinal: None,
            }),
            &[Instruction::GrantCastPlotOnResolution],
        ),
    ],
    ..CardRules::EMPTY
};
