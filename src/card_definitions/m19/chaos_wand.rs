pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(4))
        },
        one(TargetRule::OPPONENT),
        &[Instruction::ExileTargetLibraryUntilInstantSorceryCastAndBottom],
    )],
    ..CardRules::EMPTY
};
