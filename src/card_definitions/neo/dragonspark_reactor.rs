pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SELF_OR_YOUR_ARTIFACT_ENTERS,
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Charge,
            1,
        )],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(generic(4)).with_self_sacrifice(),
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
