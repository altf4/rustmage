pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::Grow {
            subject: Subject::Targets,
            power: 1,
            toughness: 0,
            amount: AmountValue::Stat(StatValue::Count(CountFilter::in_your_graveyard(
                CREATURE_KIND,
            ))),
        }],
    ),
    ..CardRules::EMPTY
};
