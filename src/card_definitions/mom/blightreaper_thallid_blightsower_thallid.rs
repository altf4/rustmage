pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Green])),
            &[
                Instruction::PhyrexianActivationCost(ChoiceColor::Green),
                Instruction::TransformSource,
            ],
        )
    }],
    extras: &CardExtras::TRANSFORMING,
    ..CardRules::EMPTY
};
