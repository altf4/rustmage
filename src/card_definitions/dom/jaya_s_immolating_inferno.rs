pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Any,
            min: 0,
            max: 3,
        }),
        &[Instruction::DamageAllTargetsScaled(AmountValue::ChosenX)],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        self_cast_guard: StepGuard::Expression {
            value: StatValue::LegendaryCreaturesOrPlaneswalkersYouControl,
            minimum: Some(1),
            maximum: None,
        },
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
