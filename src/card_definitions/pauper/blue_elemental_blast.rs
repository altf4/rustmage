pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Counter target red spell.",
            targets: one(TargetRule::SpellCharacteristics {
                colors: colors::RED,
                min_mana: 0,
                max_mana: u64::MAX,
            }),
            program: &[Instruction::Counter],
        },
        SpellMode {
            text: "Destroy target red permanent.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::PERMANENT,
                predicate: &TargetPredicate::Colors(colors::RED),
            }),
            program: &[Instruction::DESTROY],
        },
    ]),
    ..CardRules::EMPTY
};
