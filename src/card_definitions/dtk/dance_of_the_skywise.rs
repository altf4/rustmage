pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_CREATURE),
        &[
            Instruction::RemoveAbilities {
                subject: Subject::Targets,
                duration: AnimationDuration::EndOfTurn,
            },
            Instruction::ChangeForm {
                subject: Subject::Targets,
                mode: AnimationTypeMode::PreserveCardTypes,
                spec: &AnimationSpec {
                    creature_types: AnimationCreatureTypes::Named(&["Dragon", "Illusion"]),
                    base: Some((4, 4)),
                    keywords: Keywords::FLYING,
                    ..AnimationSpec::UNTIL_END_OF_TURN
                },
                colors: Some(colors::BLUE),
                base_size: None,
            },
        ],
    ),
    ..CardRules::EMPTY
};
