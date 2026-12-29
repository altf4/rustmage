pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_WHITE,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(3, &[ChoiceColor::White]))
                .with_self_sacrifice(),
            &[Instruction::create_tokens(Card(5318), 2)],
        ),
    ],
    ..CardRules::EMPTY
};
