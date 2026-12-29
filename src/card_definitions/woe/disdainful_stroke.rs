pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SpellCharacteristics {
            colors: 0,
            min_mana: 4,
            max_mana: u64::MAX,
        }),
        &[Instruction::Counter],
    ),
    ..CardRules::EMPTY
};
