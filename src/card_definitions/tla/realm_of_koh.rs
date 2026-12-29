// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessBasic,
    activated: &[
        ActivatedAbility::TAP_BLACK,
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Black]))
            },
            &[Instruction::create_tokens(Card(5705), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
