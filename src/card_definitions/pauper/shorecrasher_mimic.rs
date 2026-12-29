pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Colors {
                filter: &CastFilter::Colors {
                    filter: &CastFilter::Any,
                    mask: colors::BLUE,
                },
                mask: colors::GREEN,
            },
            ordinal: None,
        },
        &[
            Instruction::SetBaseStats {
                subject: Subject::Source,
                power: Some(5),
                toughness: Some(3),
            },
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::TRAMPLE,
            },
        ],
    )],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(1, &[ChoiceColor::Blue])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
