pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black])),
            &[Instruction::grow(Subject::Source, 1, 1)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Green])),
            &[
                Instruction::ChooseColor,
                Instruction::SetColors {
                    subject: Subject::Source,
                    colors: ColorValue::Chosen,
                    duration: AnimationDuration::EndOfTurn,
                },
            ],
        ),
    ],
    ..CardRules::EMPTY
};
