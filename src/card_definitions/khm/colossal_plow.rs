pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::AddRetainedManaScaled {
            color: 0,
            amount: AmountValue::Fixed(3),
            retention: ManaRetention::Turn,
        },
        Instruction::gain_life(3),
    ])],
    activated: &[ActivatedAbility::crew::<6>()],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 6,
            toughness: 3,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
