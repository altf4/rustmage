const ATTACKED_WITH_SPACECRAFT: StatValue = StatValue::AtLeast {
    value: &StatValue::DeclaredSubtypeAttackersThisTurn("Spacecraft"),
    minimum: 1,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        activation_generic_reductions: &[(
            0,
            ActivationGenericReduction::Stat {
                value: ATTACKED_WITH_SPACECRAFT,
                multiplier: 3,
            },
        )],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(generic(6)).with_self_sacrifice(),
        one(TargetRule::NONLAND_PERMANENT),
        &[Instruction::DESTROY],
    )],
    ..CardRules::EMPTY
};
