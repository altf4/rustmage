pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_ARTIFACT_ENTERS,
        &[
            Instruction::may_pay_generic::<1>(1),
            Instruction::lose_and_gain_life(1),
        ],
    )],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(
            StatValue::Count(CountFilter::controlled(ARTIFACT_KIND)),
            2,
        ),
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
                .with_self_sacrifice(),
            one(TargetRule::CREATURE),
            &[Instruction::DESTROY],
        )
    }],
    ..CardRules::EMPTY
};
