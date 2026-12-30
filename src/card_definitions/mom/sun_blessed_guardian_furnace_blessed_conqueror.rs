pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras::TRANSFORMING,
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Red])),
            &[
                Instruction::PhyrexianActivationCost(ChoiceColor::Red),
                Instruction::TransformSource,
            ],
        )
    }],
    ..CardRules::EMPTY
};
