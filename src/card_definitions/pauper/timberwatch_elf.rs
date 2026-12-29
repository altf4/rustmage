pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::CREATURE),
        &[Instruction::Grow {
            subject: Subject::Targets,
            amount: AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Elf"),
                ..CountFilter::battlefield(CastRelation::Any, 0)
            })),
            power: 1,
            toughness: 1,
        }],
    )],
    ..CardRules::EMPTY
};
