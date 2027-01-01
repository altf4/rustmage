pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Colors {
                    filter: &CastFilter::Any,
                    mask: colors::GREEN,
                },
                ordinal: None,
            },
            &[Instruction::gain_life(1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Enters {
                relation: CastRelation::You,
                other: false,
                predicate: EntryPredicate::Permanent {
                    kinds: LAND_KIND,
                    subtypes: &["Forest"],
                    tokens: None,
                },
            },
            &[Instruction::gain_life(1)],
        ),
    ],
    ..CardRules::EMPTY
};
