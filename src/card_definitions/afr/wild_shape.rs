pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Turtle",
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::ChangeForm {
                subject: Subject::Targets,
                mode: AnimationTypeMode::PreserveCardTypes,
                spec: &AnimationSpec {
                    creature_types: AnimationCreatureTypes::Named(&["Turtle"]),
                    base: Some((1, 3)),
                    keywords: Keywords::HEXPROOF,
                    ..AnimationSpec::UNTIL_END_OF_TURN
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
                    creature_types: AnimationCreatureTypes::Named(&["Spider"]),
                    base: Some((1, 5)),
                    keywords: Keywords::REACH,
                    ..AnimationSpec::UNTIL_END_OF_TURN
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
                    creature_types: AnimationCreatureTypes::Named(&["Elephant"]),
                    base: Some((3, 3)),
                    keywords: Keywords::TRAMPLE,
                    ..AnimationSpec::UNTIL_END_OF_TURN
                },
                colors: None,
                base_size: None,
            }],
        },
    ]),

    ..CardRules::EMPTY
};
