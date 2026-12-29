pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        once_per_turn: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Green])),
            &[
                Instruction::grow(Subject::Source, 3, 3),
                Instruction::ChangeCreatureTypesUntilEndTurn {
                    subject: Subject::Source,
                    types: &["Bear", "Berserker"],
                    additional: false,
                },
            ],
        )
    }],
    ..CardRules::EMPTY
};
