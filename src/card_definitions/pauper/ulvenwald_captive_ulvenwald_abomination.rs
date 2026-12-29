pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::DEFENDER,
    activated: &[
        ActivatedAbility::TAP_GREEN,
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Green; 2])),
            &[Instruction::TransformSource],
        ),
    ],
    extras: &CardExtras::TRANSFORMING,
    ..CardRules::EMPTY
};
