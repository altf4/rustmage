pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(generic(1))
        },
        &[Instruction::modal(&[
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
            SpellMode::untargeted(
                "Proliferate.",
                &[Instruction::Proliferate(AmountValue::Fixed(1))],
            ),
        ])],
    )],
    ..CardRules::EMPTY
};
