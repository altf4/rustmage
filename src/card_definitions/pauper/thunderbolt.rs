pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Thunderbolt deals 3 damage to target player or planeswalker.",
            targets: one(TargetRule::Union(&[
                TargetRule::PLAYER,
                object(PLANESWALKER_KIND),
            ])),
            program: &[Instruction::damage(3)],
        },
        SpellMode {
            text: "Thunderbolt deals 4 damage to target creature with flying.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Keyword(Keywords::FLYING),
            }),
            program: &[Instruction::damage(4)],
        },
    ]),
    ..CardRules::EMPTY
};
