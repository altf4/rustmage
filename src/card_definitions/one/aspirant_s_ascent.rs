pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Grow {
                subject: Subject::Targets,
                power: 1,
                toughness: 3,
            },
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::FLYING,
            },
            Instruction::GrantToxic {
                subject: Subject::Targets,
                amount: 1,
                duration: AnimationDuration::EndOfTurn,
            },
        ],
    ),
    ..CardRules::EMPTY
};
