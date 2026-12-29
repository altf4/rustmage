pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Turtle",
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::ChangeForm {
                subject: Subject::Targets,
                mode: AnimationTypeMode::PreserveCardTypes,
                spec: &AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Named(&["Turtle"]),
                    base: Some((1, 3)),
                    keywords: Keywords::HEXPROOF,
                    duration: AnimationDuration::EndOfTurn,
                },
                colors: None,
                base_size: None,
            }],
        },
        SpellMode {
            text: "Spider",
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::ChangeForm {
                subject: Subject::Targets,
                mode: AnimationTypeMode::PreserveCardTypes,
                spec: &AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Named(&["Spider"]),
                    base: Some((1, 5)),
                    keywords: Keywords::REACH,
                    duration: AnimationDuration::EndOfTurn,
                },
                colors: None,
                base_size: None,
            }],
        },
        SpellMode {
            text: "Elephant",
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::ChangeForm {
                subject: Subject::Targets,
                mode: AnimationTypeMode::PreserveCardTypes,
                spec: &AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Named(&["Elephant"]),
                    base: Some((3, 3)),
                    keywords: Keywords::TRAMPLE,
                    duration: AnimationDuration::EndOfTurn,
                },
                colors: None,
                base_size: None,
            }],
        },
    ]),

    ..CardRules::EMPTY
};
