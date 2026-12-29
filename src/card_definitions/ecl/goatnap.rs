// Direct typed behavior from the pinned Oracle and complete XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::GainControlUntilEndTurn,
            Instruction::Untap(Subject::Targets),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HASTE,
            },
            Instruction::IfSubject {
                subject: Subject::Targets,
                filter: CreatureFilter {
                    subtype: Some("Goat"),
                    ..CreatureFilter::ANY
                },
                skip: 1,
            },
            Instruction::grow(Subject::Targets, 3, 0),
        ],
    ),
    ..CardRules::EMPTY
};
