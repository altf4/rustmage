pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(0, &[ChoiceColor::Blue, ChoiceColor::Black]),
            ManaCost::with_symbols(0, &[ChoiceColor::Black; 2]),
        ],
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Blue])),
                one(TargetRule::PLAYER),
                &[Instruction::Draw(
                    PlayerSet::Targeted,
                    AmountValue::Fixed(1),
                )],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Black])),
                one(TargetRule::PLAYER),
                &[Instruction::discard_from(
                    PlayerSet::Targeted,
                    AmountValue::Fixed(1),
                )],
            )
        },
    ],
    ..CardRules::EMPTY
};
