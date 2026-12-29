pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::AttachedCreatureBecomesTapped,
        &[Instruction::put_counters(
            Subject::Event,
            CounterKind::ZeroMinusTwo,
            1,
        )],
    )],

    ..CardRules::EMPTY
};
