// Reverified complete typed behavior against pinned DFT Oracle and full XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(generic(3)).with_self_sacrifice(),
            one(TargetRule::CREATURE),
            &[Instruction::damage(3)],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(generic(6)).with_self_sacrifice(),
            one(TargetRule::CreatureOrVehicle(CastRelation::Any)),
            &[Instruction::DESTROY],
        ),
    ],
    ..CardRules::EMPTY
};
