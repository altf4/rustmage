// Complete Aura: freeze qualification at upkeep; the upkeep player remains active through resolution.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::When {
            guard: StepGuard::AttachedControllerTurn,
            event: &TriggerCondition::EACH_UPKEEP,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Active, AmountValue::Fixed(1))],
    }],
    ..CardRules::EMPTY
};
