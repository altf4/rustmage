pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target player draws two cards and loses 2 life.",
            targets: one(TargetRule::PLAYER),
            program: &[
                Instruction::Draw(PlayerSet::Targeted, AmountValue::Fixed(2)),
                Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(2)),
            ],
        },
        SpellMode {
            text: "Target creature gets +2/+2 and gains lifelink until end of turn.",
            targets: one(TargetRule::CREATURE),
            program: &[
                Instruction::grow(Subject::Targets, 2, 2),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::LIFELINK,
                },
            ],
        },
    ]),
    ..CardRules::EMPTY
};
