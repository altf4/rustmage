pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::ChangeForm {
            subject: Subject::Targets,
            mode: AnimationTypeMode::PreserveCardTypes,
            spec: &AnimationSpec {
                creature_types: AnimationCreatureTypes::Named(&["Serpent"]),
                base: Some((5, 5)),
                ..AnimationSpec::UNTIL_END_OF_TURN
            },
            colors: Some(colors::BLUE),
            base_size: None,
        }],
    ),
    ..CardRules::EMPTY
};
