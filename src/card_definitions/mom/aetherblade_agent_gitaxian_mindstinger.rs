pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::DEATHTOUCH,
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Blue])),
            &[
                Instruction::PhyrexianActivationCost(ChoiceColor::Blue),
                Instruction::TransformSource,
            ],
        )
    }],
    extras: &CardExtras::TRANSFORMING,
    ..CardRules::EMPTY
};
