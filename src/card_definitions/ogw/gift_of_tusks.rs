pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::RemoveAbilities {
                subject: Subject::Targets,
                duration: AnimationDuration::EndOfTurn,
            },
            Instruction::ChangeForm {
                subject: Subject::Targets,
                mode: AnimationTypeMode::PreserveCardTypes,
                spec: &AnimationSpec {
                    creature_types: AnimationCreatureTypes::Named(&["Elephant"]),
                    base: Some((3, 3)),
                    ..AnimationSpec::UNTIL_END_OF_TURN
                },
                colors: Some(colors::GREEN),
                base_size: None,
            },
        ],
    ),
    ..CardRules::EMPTY
};
