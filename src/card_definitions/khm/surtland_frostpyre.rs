pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_RED,
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    tap: true,
                    sacrifice: true,
                    ..ActivationCost::mana(ManaCost::with_symbols(
                        2,
                        &[ChoiceColor::Blue, ChoiceColor::Blue, ChoiceColor::Red],
                    ))
                },
                &[
                    Instruction::scry(2),
                    Instruction::damage_group(BattlefieldGroup::CREATURES, AmountValue::Fixed(2)),
                ],
            )
        },
    ],
    ..CardRules::EMPTY
};
