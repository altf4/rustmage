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
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Named(&["Snake"]),
                    base: Some((1, 1)),
                    keywords: Keywords::NONE,
                    duration: AnimationDuration::EndOfTurn,
                },
                colors: Some(colors::GREEN),
                base_size: None,
            },
            Instruction::draw(1),
        ],
    ),
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(2, &[ChoiceColor::Blue])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
