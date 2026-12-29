pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(3, TargetRule::Any),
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
