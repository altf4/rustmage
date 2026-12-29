pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::CANT_BE_BLOCKED,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::DISCARD),
            ..ActivationCost::mana(ManaCost::BLUE)
        },
        &[Instruction::ReturnSourceToHand(TargetZone::Battlefield)],
    )],
    ..CardRules::EMPTY
};
