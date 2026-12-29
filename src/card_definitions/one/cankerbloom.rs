pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(&[
            SpellMode {
                text: "Destroy target artifact.",
                targets: one(TargetRule::ARTIFACT),
                program: &[Instruction::DESTROY],
            },
            SpellMode {
                text: "Destroy target enchantment.",
                targets: one(TargetRule::ENCHANTMENT),
                program: &[Instruction::DESTROY],
            },
            SpellMode {
                text: "Proliferate.",
                targets: TargetPlan::NONE,
                program: &[Instruction::Proliferate(AmountValue::Fixed(1))],
            },
        ])],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
