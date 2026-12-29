const GREATEST_OTHER: AmountValue = AmountValue::Sum(&[
    AmountValue::Stat(StatValue::GreatestManaValue(CountFilter {
        other: true,
        ..CountFilter::controlled(0)
    })),
    AmountValue::Fixed(1),
]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_UPKEEP,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::CastHandPermanentFreeAtManaValue(GREATEST_OTHER),
            Instruction::IfOfferedCastCommitted { skip: 1 },
            Instruction::scry(1),
        ],
    }],
    ..CardRules::EMPTY
};
