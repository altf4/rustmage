pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_BLUE,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(4, &[ChoiceColor::Blue]))
                .with_self_sacrifice(),
            &[Instruction::draw(2)],
        ),
    ],
    ..CardRules::EMPTY
};
