pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    extras: &CardExtras::TRANSFORMING,
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Black])),
            &[
                Instruction::PhyrexianActivationCost(ChoiceColor::Black),
                Instruction::TransformSource,
            ],
        )
    }],
    ..CardRules::EMPTY
};
