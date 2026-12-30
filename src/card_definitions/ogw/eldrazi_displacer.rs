pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost {
            generic: 2,
            colored: [0, 0, 0, 0, 0, 1],
        }),
        one(TargetRule::OTHER_CREATURE),
        &[Instruction::BlinkImmediately {
            counter: None,
            tapped: true,
        }],
    )],
    extras: &CardExtras {
        devoid: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
