// Oracle and pinned XMage evidence are recorded in the paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksOrBlocks,
        &[Instruction::Grow {
            subject: Subject::Source,
            amount: AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Spider"),
                ..CountFilter::controlled(0)
            })),
            power: 1,
            toughness: 1,
        }],
    )],
    activated: &[ActivatedAbility::crew::<2>()],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 3,
            toughness: 3,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
