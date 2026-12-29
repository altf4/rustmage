pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::OwnTurn,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(1))
            },
            one(TargetRule::YOUR_CREATURE),
            &[Instruction::ReturnTargetAndAttachedAurasToHand],
        )
    }],
    ..CardRules::EMPTY
};
