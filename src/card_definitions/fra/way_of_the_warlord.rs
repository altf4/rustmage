// Direct Oracle and pinned XMage behavior; gated pending integration validation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::EnsureJaceToken,
        Instruction::EmpowerJace(AmountValue::Fixed(5)),
    ])],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledPlaneswalkerActivation(0)],
    }],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::loyalty(-4),
            TargetPlan::Groups(&[
                TargetSpec::up_to(1, TargetRule::CREATURE_OR_PLANESWALKER),
                TargetSpec::one(TargetRule::PLAYER),
            ]),
            &[Instruction::DamageByGroup { first: 2, other: 2 }],
        )
    }],
    ..CardRules::EMPTY
};
