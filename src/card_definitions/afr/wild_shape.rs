pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Turtle",
            targets: one(TargetRule::creature_you_control()),
            program: &[Instruction::ChangeTargetCreatureForm(AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Named(&["Turtle"]),
                base: Some((1, 3)),
                keywords: Keywords::HEXPROOF,
                duration: AnimationDuration::EndOfTurn,
            })],
        },
        SpellMode {
            text: "Spider",
            targets: one(TargetRule::creature_you_control()),
            program: &[Instruction::ChangeTargetCreatureForm(AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Named(&["Spider"]),
                base: Some((1, 5)),
                keywords: Keywords::REACH,
                duration: AnimationDuration::EndOfTurn,
            })],
        },
        SpellMode {
            text: "Elephant",
            targets: one(TargetRule::creature_you_control()),
            program: &[Instruction::ChangeTargetCreatureForm(AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Named(&["Elephant"]),
                base: Some((3, 3)),
                keywords: Keywords::TRAMPLE,
                duration: AnimationDuration::EndOfTurn,
            })],
        },
    ]),

    ..CardRules::EMPTY
};
