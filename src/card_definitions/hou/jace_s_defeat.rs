pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SpellCharacteristics {
            colors: colors::BLUE,
            min_mana: 0,
            max_mana: u64::MAX,
        }),
        &[
            Instruction::IfTargetStackSpellHasSubtype {
                kinds: PLANESWALKER_KIND,
                subtype: "Jace",
                skip: 3,
            },
            Instruction::Counter,
            Instruction::scry(2),
            Instruction::Skip(1),
            Instruction::Counter,
        ],
    ),
    ..CardRules::EMPTY
};
