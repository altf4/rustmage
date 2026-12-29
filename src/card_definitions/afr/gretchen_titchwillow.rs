pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(
            2,
            &[ChoiceColor::Blue, ChoiceColor::Green],
        )),
        &[
            Instruction::draw(1),
            Instruction::MayPutHandLand {
                tapped: false,
                skip: 0,
            },
        ],
    )],

    ..CardRules::EMPTY
};
