pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::Grow {
                subject: Subject::Targets,
                amount: AmountValue::Stat(StatValue::GreatestManaValue(CountFilter::controlled(0))),
                power: 1,
                toughness: 1,
            },
            Instruction::Untap(Subject::Targets),
        ],
    ),
    ..CardRules::EMPTY
};
