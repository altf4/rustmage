pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(2))
            },
            &[Instruction::surveil(1)],
        ),
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(generic(6))
            },
            one(TargetRule::NONLAND_PERMANENT),
            &[Instruction::DESTROY],
        ),
    ],
    ..CardRules::EMPTY
};
