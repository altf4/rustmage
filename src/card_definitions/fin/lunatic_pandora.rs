pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(2)),
            &[Instruction::surveil(1)],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(generic(6)).with_self_sacrifice(),
            one(TargetRule::NONLAND_PERMANENT),
            &[Instruction::DESTROY],
        ),
    ],
    ..CardRules::EMPTY
};
