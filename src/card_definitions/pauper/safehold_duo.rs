pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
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
            &[Instruction::grow(Subject::Source, 1, 1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Colors {
                    filter: &CastFilter::Any,
                    mask: colors::WHITE,
                },
                ordinal: None,
            },
            &[Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::VIGILANCE,
            }],
        ),
    ],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(3, &[ChoiceColor::White])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
