// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    keywords: Keywords::TRAMPLE,
    extras: &CardExtras::TRANSFORMING,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::ExileEachLibraryThroughFirstNonlandCastFree,
    ])],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(9, &[ChoiceColor::Green])),
            &[
                Instruction::PhyrexianActivationCost(ChoiceColor::Green),
                Instruction::TransformSource,
            ],
        )
    }],
    ..CardRules::EMPTY
};
