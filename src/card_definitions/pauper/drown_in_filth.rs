pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::mill(PlayerSet::Controller, 4),
            Instruction::Grow {
                subject: Subject::Targets,
                power: -1,
                toughness: -1,
                amount: AmountValue::Stat(StatValue::Count(CountFilter::in_your_graveyard(
                    LAND_KIND,
                ))),
            },
        ],
    ),
    ..CardRules::EMPTY
};
