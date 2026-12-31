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
                    creature_types: AnimationCreatureTypes::Named(&["Frog"]),
                    base: Some((1, 1)),
                    ..AnimationSpec::UNTIL_END_OF_TURN
                },
                colors: Some(colors::BLUE),
                base_size: None,
            },
        ],
    ),
    ..CardRules::EMPTY
};
