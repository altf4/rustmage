pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_BLACK,
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost {
                    tap: true,
                    sacrifice: true,
                    ..ActivationCost::mana(ManaCost::with_symbols(
                        1,
                        &[ChoiceColor::Black, ChoiceColor::Red, ChoiceColor::Red],
                    ))
                },
                one(TargetRule::PLAYER),
                &[
                    Instruction::damage(3),
                    Instruction::discard_from(PlayerSet::Targeted, AmountValue::Fixed(1)),
                ],
            )
        },
    ],
    ..CardRules::EMPTY
};
