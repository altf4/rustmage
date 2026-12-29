pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(3, TargetRule::Any),
        &[Instruction::DamageAllTargetsScaled(AmountValue::ChosenX)],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        self_cast_guard: StepGuard::at_least(
            StatValue::LegendaryCreaturesOrPlaneswalkersYouControl,
            1,
        ),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
