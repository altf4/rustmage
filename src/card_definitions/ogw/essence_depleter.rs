pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost {
            generic: 1,
            colored: [0, 0, 0, 0, 0, 1],
        }),
        one(TargetRule::OPPONENT),
        &[
            Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(1)),
            Instruction::gain_life(1),
        ],
    )],
    extras: &CardExtras {
        devoid: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
