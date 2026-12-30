pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 2),
    activated: &[
        ActivatedAbility::tap(&[Instruction::AddMana(
            ManaProduction::ControlledLandManaTypes {
                gates_only: false,
                with_plus_one: Some(3),
            },
        )]),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Green; 2])),
            &[Instruction::Adapt(3)],
        ),
    ],
    ..CardRules::EMPTY
};
