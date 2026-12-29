pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::TAP_BLACK,
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black; 2]))
            },
            &[Instruction::draw(2), Instruction::lose_life(2)],
        ),
    ],
    ..CardRules::EMPTY
};
