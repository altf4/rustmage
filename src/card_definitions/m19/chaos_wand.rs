pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(generic(4)),
        one(TargetRule::OPPONENT),
        &[Instruction::ExileTargetLibraryUntilInstantSorceryCastAndBottom],
    )],
    ..CardRules::EMPTY
};
