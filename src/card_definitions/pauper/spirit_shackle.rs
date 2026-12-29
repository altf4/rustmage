pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::AttachedCreatureBecomesTapped,
        &[Instruction::PutCountersOnEventPermanent {
            kind: CounterKind::ZeroMinusTwo,
            amount: 1,
        }],
    )],

    ..CardRules::EMPTY
};
