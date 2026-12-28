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
            Instruction::grow(Subject::Targets, 2, 2),
            Instruction::grow(Subject::Targets, 2, 2),
        ],
    ),
    ..CardRules::EMPTY
};
