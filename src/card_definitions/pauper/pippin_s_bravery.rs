pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::MaySacrificeForManaValue {
                filter: SacrificeFilter {
                    subtype: Some("Food"),
                    ..SacrificeFilter::ANY
                },
                skip: 1,
            },
            Instruction::Grow {
                subject: Subject::Targets,
                power: 2,
                toughness: 2,
            },
            Instruction::Grow {
                subject: Subject::Targets,
                power: 2,
                toughness: 2,
            },
        ],
    ),
    ..CardRules::EMPTY
};
