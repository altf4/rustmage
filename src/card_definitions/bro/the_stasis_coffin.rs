pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            exile_self: true,
            ..ActivationCost::mana_and_tap(generic(2))
        },
        &[Instruction::PlayerProtectionUntilNextTurn],
    )],
    ..CardRules::EMPTY
};
