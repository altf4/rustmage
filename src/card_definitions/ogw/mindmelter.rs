pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::CANT_BE_BLOCKED,
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost {
                generic: 3,
                colored: [0, 0, 0, 0, 0, 1],
            }),
            one(TargetRule::OPPONENT),
            &[Instruction::exile_from_hand(PlayerSet::Targeted, 1)],
        )
    }],
    extras: &CardExtras {
        devoid: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
