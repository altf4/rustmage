pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Exile target land creature.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::LAND,
                predicate: &TargetPredicate::Kinds(CREATURE_KIND),
            }),
            program: &[Instruction::EXILE],
        },
        SpellMode {
            text: "Deal 4 damage to target player or planeswalker.",
            targets: one(TargetRule::Union(&[
                TargetRule::PLAYER,
                TargetRule::PLANESWALKER,
            ])),
            program: &[Instruction::damage(4)],
        },
    ]),
    extras: &CardExtras {
        devoid: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
