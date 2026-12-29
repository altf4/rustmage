pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Keep Out deals 4 damage to target tapped creature.",
            targets: one(TargetRule::Object(ObjectTarget {
                kinds: CREATURE_KIND,
                tapped: true,
                ..ObjectTarget::ANY
            })),
            program: &[Instruction::damage(4)],
        },
        SpellMode {
            text: "Destroy target enchantment.",
            targets: one(TargetRule::ENCHANTMENT),
            program: &[Instruction::DESTROY],
        },
    ]),
    ..CardRules::EMPTY
};
