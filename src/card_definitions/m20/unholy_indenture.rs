pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttachedCreatureDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnFromDeath(
            ReturnSpec::YOUR_CONTROL.with_counter(CounterKind::PlusOne, 1),
        )],
    }],
    ..CardRules::EMPTY
};
