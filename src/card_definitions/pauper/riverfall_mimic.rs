pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Colors {
                filter: &CastFilter::Colors {
                    filter: &CastFilter::Any,
                    mask: colors::RED,
                },
                mask: colors::BLUE,
            },
            ordinal: None,
        },
        &[
            Instruction::SetBaseStats {
                subject: Subject::Source,
                power: Some(3),
                toughness: Some(3),
            },
            Instruction::cannot_be_blocked(Subject::Source),
        ],
    )],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(1, &[ChoiceColor::Red])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
