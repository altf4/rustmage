// Complete Oracle/XMage: one discard-batch trigger retaining its actual count.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Discarded {
            relation: CastRelation::You,
            one_or_more: true,
        },
        &[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card(5258),
            amount: AmountValue::DiscardEventAmount,
            tapped: true,
        }],
    )],
    activated: &[ActivatedAbility::crew::<2>()],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 5,
            toughness: 5,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
