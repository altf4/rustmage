pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::CANT_BLOCK,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            life: 1,
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Black]))
        },
        &[Instruction::ReturnSourceToHand(TargetZone::Battlefield)],
    )],
    ..CardRules::EMPTY
};
