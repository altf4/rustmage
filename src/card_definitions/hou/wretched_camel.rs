const DESERTS: StepGuard = StepGuard::Expression {
    value: StatValue::CountUnion(&[
        CountFilter {
            subtype: Some("Desert"),
            ..CountFilter::controlled(0)
        },
        CountFilter {
            subtype: Some("Desert"),
            ..CountFilter::in_your_graveyard(0)
        },
    ]),
    minimum: Some(1),
    maximum: None,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: DESERTS,
            event: &TriggerCondition::SelfDies,
        },
        targets: one(TargetRule::PLAYER),
        program: &[Instruction::Discard(
            PlayerSet::Targeted,
            AmountValue::Fixed(1),
        )],
    }],
    ..CardRules::EMPTY
};
