pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_CREATURE_ENTERS,
            &[Instruction::scry(1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Targeted {
                    filter: &CastFilter::Any,
                    target: CastTarget::Creature(CastRelation::You),
                },
                ordinal: None,
            },
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
