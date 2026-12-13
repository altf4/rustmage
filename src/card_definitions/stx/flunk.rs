pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::RememberCount(AmountValue::TargetPermanentStat {
                group: 0,
                value: StatValue::ControllerHandSize,
            }),
            Instruction::GrowScaled {
                subject: Subject::Targets,
                power: -1,
                toughness: -1,
                amount: AmountValue::MovedCountShortfall(7),
            },
        ],
    ),
    ..CardRules::EMPTY
};
