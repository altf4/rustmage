const ANGEL: Card = Card::from_catalogue_id(5569);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::FLYING
        .union(Keywords::FIRST_STRIKE)
        .union(Keywords::VIGILANCE),
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 5,
            toughness: 5,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::CreateTokensAttacking {
            token: ANGEL,
            amount: AmountValue::Fixed(2),
            tapped: false,
        },
    ])],
    activated: &[ActivatedAbility::crew::<4>()],
    ..CardRules::EMPTY
};
