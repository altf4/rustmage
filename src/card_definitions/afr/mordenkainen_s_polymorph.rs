pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::ChangeForm {
            subject: Subject::Targets,
            mode: AnimationTypeMode::PreserveCardTypes,
            spec: &AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Named(&["Dragon"]),
                base: Some((4, 4)),
                keywords: Keywords::FLYING,
                duration: AnimationDuration::EndOfTurn,
            },
            colors: None,
            base_size: None,
        }],
    ),

    ..CardRules::EMPTY
};
