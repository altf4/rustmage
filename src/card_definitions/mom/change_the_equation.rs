pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Counter a spell of mana value up to two",
            targets: one(TargetRule::SpellCharacteristics {
                colors: 0,
                min_mana: 0,
                max_mana: 2,
            }),
            program: &[Instruction::Counter],
        },
        SpellMode {
            text: "Counter a red or green spell of mana value up to six",
            targets: one(TargetRule::SpellCharacteristics {
                colors: colors::RED | colors::GREEN,
                min_mana: 0,
                max_mana: 6,
            }),
            program: &[Instruction::Counter],
        },
    ]),
    ..CardRules::EMPTY
};
