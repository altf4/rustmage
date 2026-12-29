pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            exile_self: true,
            ..ActivationCost::mana(generic(2))
        },
        &[Instruction::PlayerProtectionUntilNextTurn],
    )],
    ..CardRules::EMPTY
};
