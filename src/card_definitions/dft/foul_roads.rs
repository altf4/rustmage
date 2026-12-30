// Direct typed behavior from the complete pinned Oracle and XMage bodies.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessControlsEitherSubtype("Mount", "Vehicle"),
    activated: &[
        ActivatedAbility::TAP_BLACK,
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana_and_tap(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
                    .with_self_sacrifice(),
                &[Instruction::create_tokens(Card(5422), 1)],
            )
        },
    ],
    ..CardRules::EMPTY
};
