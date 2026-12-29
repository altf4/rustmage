pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 3, 3),
            Instruction::Grow {
                subject: Subject::Targets,
                amount: AmountValue::Stat(StatValue::NamedCount {
                    filter: CountFilter::in_your_graveyard(0),
                    name: "Growth Cycle",
                }),
                power: 2,
                toughness: 2,
            },
        ],
    ),
    ..CardRules::EMPTY
};
