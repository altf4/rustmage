pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::Attacking,
        }),
        &[
            Instruction::Grow {
                subject: Subject::Targets,
                power: 2,
                toughness: 2,
            },
            Instruction::GrantCreaturesWithoutSubtype {
                filter: CreatureFilter {
                    attacking: true,
                    ..CreatureFilter::ANY
                },
                subtype: "Human",
                keywords: Keywords::TRAMPLE,
            },
        ],
    ),
    ..CardRules::EMPTY
};
