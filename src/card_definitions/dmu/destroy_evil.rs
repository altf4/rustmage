pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy target creature with toughness 4 or greater.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::ToughnessAtLeast(4),
            }),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Destroy target enchantment.",
            targets: one(TargetRule::ENCHANTMENT),
            program: &[Instruction::DESTROY],
        },
    ]),
    ..CardRules::EMPTY
};
