pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Boros Charm deals 4 damage to target player or planeswalker.",
            targets: one(TargetRule::Union(&[
                TargetRule::PLAYER,
                TargetRule::PLANESWALKER,
            ])),
            program: &[Instruction::damage(4)],
        },
        SpellMode::untargeted(
            "Permanents you control gain indestructible until end of turn.",
            &[Instruction::GrantPermanentsThisTurn(
                Keywords::INDESTRUCTIBLE,
            )],
        ),
        SpellMode {
            text: "Target creature gains double strike until end of turn.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::DOUBLE_STRIKE,
            }],
        },
    ]),
    ..CardRules::EMPTY
};
