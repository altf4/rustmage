pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    extras: &CardExtras::TRANSFORMING,
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::White])),
            &[
                Instruction::PhyrexianActivationCost(ChoiceColor::White),
                Instruction::TransformSource,
            ],
        )
    }],
    ..CardRules::EMPTY
};
