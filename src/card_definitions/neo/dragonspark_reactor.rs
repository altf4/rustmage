pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_ARTIFACT_ENTERS,
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Charge,
            1,
        )],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(generic(4))
        },
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::PLAYER),
            TargetSpec::up_to(1, TargetRule::CREATURE),
        ]),
        &[Instruction::DamageAllTargetsScaled(
            AmountValue::SourceCounterQuantity(CounterKind::Charge),
        )],
    )],
    ..CardRules::EMPTY
};
