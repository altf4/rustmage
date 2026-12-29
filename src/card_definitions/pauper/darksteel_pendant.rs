pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(generic(1)),
        &[Instruction::scry(1)],
    )],
    keywords: Keywords::INDESTRUCTIBLE,
    ..CardRules::EMPTY
};
