pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SpellCharacteristics {
            colors: 0,
            min_mana: 2,
            max_mana: 2,
        }),
        &[Instruction::Counter],
    ),
    ..CardRules::EMPTY
};
