// Complete pinned Oracle and XMage behavior, with actual card-specific outcome proof.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(3)),
        Instruction::gain_life(3),
    ])],
    activated: &[ActivatedAbility::crew::<2>()],
    keywords: Keywords::TRAMPLE,
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 6,
            toughness: 6,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
