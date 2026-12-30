pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target creature has base power and toughness 1/1 until end of turn.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::SetBaseStats {
                subject: Subject::Targets,
                power: Some(1),
                toughness: Some(1),
            }],
        },
        SpellMode {
            text: "Target creature has base power and toughness 4/5 until end of turn.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::SetBaseStats {
                subject: Subject::Targets,
                power: Some(4),
                toughness: Some(5),
            }],
        },
    ]),
    ..CardRules::EMPTY
};
