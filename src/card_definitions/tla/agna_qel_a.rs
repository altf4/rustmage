pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_BLUE,
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Blue]))
            },
            &[Instruction::draw(1), Instruction::discard(1)],
        ),
    ],
    entry: EntryTapped::UnlessBasic,
    ..CardRules::EMPTY
};
