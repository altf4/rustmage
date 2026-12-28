pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttachedCreatureBecomesTapped,
        targets: TargetPlan::NONE,
        program: &[Instruction::PutCountersOnEventPermanent {
            kind: CounterKind::ZeroMinusTwo,
            amount: 1,
        }],
    }],

    ..CardRules::EMPTY
};
