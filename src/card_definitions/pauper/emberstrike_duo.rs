pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Colors {
                    filter: &CastFilter::Any,
                    mask: colors::BLACK,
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
                    mask: colors::RED,
                },
                ordinal: None,
            },
            &[Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::FIRST_STRIKE,
            }],
        ),
    ],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(1, &[ChoiceColor::Red])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
