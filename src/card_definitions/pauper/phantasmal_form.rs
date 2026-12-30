pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(2, TargetRule::CREATURE),
        &[
            Instruction::AddCharacteristics {
                subject: Subject::Targets,
                addition: CharacteristicAddition {
                    card_types: 0,
                    creature_types: &["Illusion"],
                    colors: colors::BLUE,
                    duration: AnimationDuration::EndOfTurn,
                },
            },
            Instruction::SetBaseStats {
                subject: Subject::Targets,
                power: Some(3),
                toughness: Some(3),
            },
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::FLYING,
            },
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
