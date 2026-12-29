pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::NONLAND_PERMANENT),
        &[
            Instruction::RemoveAbilities {
                subject: Subject::Targets,
                duration: AnimationDuration::EndOfTurn,
            },
            Instruction::SetColors {
                subject: Subject::Targets,
                colors: ColorValue::Fixed(colors::BLUE),
                duration: AnimationDuration::EndOfTurn,
            },
            Instruction::may(2),
            Instruction::ChangeForm {
                subject: Subject::Targets,
                mode: AnimationTypeMode::ReplaceWithCreature,
                spec: &AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Named(&["Frog"]),
                    base: Some((1, 1)),
                    keywords: Keywords::NONE,
                    duration: AnimationDuration::EndOfTurn,
                },
                colors: None,
                base_size: None,
            },
            Instruction::Skip(1),
            Instruction::ChangeForm {
                subject: Subject::Targets,
                mode: AnimationTypeMode::ReplaceWithCreature,
                spec: &AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Named(&["Octopus"]),
                    base: Some((4, 4)),
                    keywords: Keywords::NONE,
                    duration: AnimationDuration::EndOfTurn,
                },
                colors: None,
                base_size: None,
            },
        ],
    ),
    ..CardRules::EMPTY
};
