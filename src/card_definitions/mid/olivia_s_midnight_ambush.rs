pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::IsDayNight(DayNight::Night)),
                minimum: 1,
                skip: 2,
            },
            Instruction::Grow {
                subject: Subject::Targets,
                power: -13,
                toughness: -13,
            },
            Instruction::Skip(1),
            Instruction::Grow {
                subject: Subject::Targets,
                power: -2,
                toughness: -2,
            },
        ],
    ),
    ..CardRules::EMPTY
};
