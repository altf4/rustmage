const GREATEST_OTHER: AmountValue = AmountValue::Sum(&[
    AmountValue::Stat(StatValue::GreatestManaValue(CountFilter {
        zone: CountZone::Battlefield,
        relation: 0,
        kind: 0,
        exclude: 0,
        subtype: None,
        basic: false,
        other: true,
        cards_only: false,
    })),
    AmountValue::Fixed(1),
]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::CastHandPermanentFreeAtManaValue(GREATEST_OTHER),
            Instruction::IfOfferedCastCommitted { skip: 1 },
            Instruction::Scry(1),
        ],
    }],
    ..CardRules::EMPTY
};
