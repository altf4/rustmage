pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(ManaCost {
            generic: 0,
            colored: [0, 0, 0, 0, 0, 1],
        }),
        one(TargetRule::CREATURE),
        &[Instruction::Tap(Subject::Targets)],
    )],
    extras: &CardExtras {
        devoid: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
