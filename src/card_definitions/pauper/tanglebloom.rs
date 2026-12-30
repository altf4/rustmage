pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(generic(1)),
        &[Instruction::gain_life(1)],
    )],
    ..CardRules::EMPTY
};
