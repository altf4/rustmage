pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Thunderbolt deals 3 damage to target player or planeswalker.",
            targets: one(TargetRule::Union(&[
                TargetRule::Player {
                    opponent_only: false,
                },
                object(64),
            ])),
            program: &[Instruction::Damage(3)],
        },
        SpellMode {
            text: "Thunderbolt deals 4 damage to target creature with flying.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::Keyword(Keywords::FLYING),
            }),
            program: &[Instruction::Damage(4)],
        },
    ]),
    ..CardRules::EMPTY
};
