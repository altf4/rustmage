pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEnters,
            guard: StepGuard::OpponentLostLife,
        },
        targets: TargetPlan::Single(TargetSpec {
            rule: object(1 | 64),
            min: 0,
            max: 1,
        }),
        program: &[Instruction::DamageScaled(AmountValue::Stat(
            StatValue::Count(CountFilter {
                zone: CountZone::Battlefield,
                relation: 0,
                kind: 0,
                exclude: 0,
                subtype: Some("Vampire"),
                basic: false,
                other: false,
                cards_only: false,
            }),
        ))],
    }],
    ..CardRules::EMPTY
};
