// Direct Oracle and pinned XMage behavior; gated pending integration validation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::EnsureJaceToken,
            Instruction::EmpowerJace(AmountValue::Fixed(5)),
        ],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledPlaneswalkerActivation(0)],
    }],
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        once_per_turn: false,
        sorcery: true,
        cost: ActivationCost {
            colored: [0; 6],
            generic: 0,
            alternatives: &[],
            additional: None,
            mana_component: false,
            tap: false,
            sacrifice: false,
            exile_self: false,
            discard: false,
            life: 0,
            remove: None,
            loyalty: Some(-4),
        },
        targets: TargetPlan::Groups(&[
            TargetSpec::up_to(1, TargetRule::CREATURE_OR_PLANESWALKER),
            TargetSpec::one(TargetRule::PLAYER),
        ]),
        program: &[Instruction::DamageByGroup { first: 2, other: 2 }],
    }],
    ..CardRules::EMPTY
};
