pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Colors {
                filter: &CastFilter::Colors {
                    filter: &CastFilter::Any,
                    mask: colors::GREEN,
                },
                mask: colors::BLACK,
            },
            ordinal: None,
        },
        &[
            Instruction::SetBaseStats {
                subject: Subject::Source,
                power: Some(4),
                toughness: Some(5),
            },
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::WITHER,
            },
        ],
    )],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(1, &[ChoiceColor::Green])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
