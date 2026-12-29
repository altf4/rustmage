pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::ChangeTargetCreatureForm(AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Named(&["Serpent"]),
                base: Some((5, 5)),
                keywords: Keywords::NONE,
                duration: AnimationDuration::EndOfTurn,
            }),
            Instruction::SetColors {
                subject: Subject::Targets,
                colors: ColorValue::Fixed(colors::BLUE),
                duration: AnimationDuration::EndOfTurn,
            },
        ],
    ),
    ..CardRules::EMPTY
};
