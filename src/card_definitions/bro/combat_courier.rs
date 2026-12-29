pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::mana(generic(2))
            },
            &[Instruction::draw(1)],
        ),
        ActivatedAbility::unearth(ManaCost::with_symbols(0, &[ChoiceColor::Blue])),
    ],
    ..CardRules::EMPTY
};
