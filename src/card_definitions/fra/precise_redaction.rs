pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SpellCharacteristics {
            colors: colors::WHITE | colors::BLACK,
            min_mana: 0,
            max_mana: u64::MAX,
        }),
        &[Instruction::Counter],
    ),
    ..CardRules::EMPTY
};
