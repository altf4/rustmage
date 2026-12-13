pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::IfLiveTarget {
                predicate: LiveTargetPredicate::Colors(1),
                skip: 2,
            },
            Instruction::Grow {
                subject: Subject::Targets,
                power: -4,
                toughness: -4,
            },
            Instruction::Skip(1),
            Instruction::Grow {
                subject: Subject::Targets,
                power: -4,
                toughness: -1,
            },
        ],
    ),

    ..CardRules::EMPTY
};
