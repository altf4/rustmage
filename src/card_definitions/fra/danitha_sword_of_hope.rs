pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OncePerTurn(&TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::AnyOf(&[
                CastFilter::Subtype("Equipment"),
                CastFilter::Targeted {
                    filter: &CastFilter::Any,
                    target: CastTarget::Creature(CastRelation::You),
                },
            ]),
            ordinal: None,
        }),
        &[Instruction::draw(1)],
    )],
    keywords: Keywords::FIRST_STRIKE,
    ..CardRules::EMPTY
};
