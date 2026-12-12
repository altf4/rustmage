pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target creature gets -5/-5 until end of turn.",
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
            program: &[Instruction::Grow {
                subject: Subject::Targets,
                power: -5,
                toughness: -5,
            }],
        },
        SpellMode {
            text: "Creature tokens get -2/-2 until end of turn.",
            targets: TargetPlan::NONE,
            program: &[Instruction::GrowCreatures {
                filter: CreatureFilter {
                    relation: -1,
                    other: false,
                    subtype: None,
                    keyword: Keywords::NONE,
                    attacking: false,
                    tokens: Some(true),
                    artifact: false,
                },
                power: -2,
                toughness: -2,
            }],
        },
    ]),
    ..CardRules::EMPTY
};
