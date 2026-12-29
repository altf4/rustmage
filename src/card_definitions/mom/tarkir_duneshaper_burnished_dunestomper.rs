pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Green])),
            &[
                Instruction::PhyrexianActivationCost(ChoiceColor::Green),
                Instruction::TransformSource,
            ],
        )
    }],
    ..CardRules::EMPTY
};
