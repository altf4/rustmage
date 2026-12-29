// Reverified complete typed behavior against pinned DFT Oracle and full XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(generic(3))
            },
            one(TargetRule::CREATURE),
            &[Instruction::damage(3)],
        ),
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(generic(6))
            },
            one(TargetRule::CreatureOrVehicle(CastRelation::Any)),
            &[Instruction::DESTROY],
        ),
    ],
    ..CardRules::EMPTY
};
