pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost {
            generic: 2,
            colored: [0, 0, 0, 0, 0, 1],
        }),
        &[Instruction::ProhibitBlocksByGreaterToughnessThisTurn],
    )],
    extras: &CardExtras {
        devoid: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
