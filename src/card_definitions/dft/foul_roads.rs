// Direct typed behavior from the complete pinned Oracle and XMage bodies.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessControlsEitherSubtype("Mount", "Vehicle"),
    activated: &[
        ActivatedAbility::TAP_BLACK,
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    tap: true,
                    sacrifice: true,
                    ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
                },
                &[Instruction::create_tokens(Card(5422), 1)],
            )
        },
    ],
    ..CardRules::EMPTY
};
