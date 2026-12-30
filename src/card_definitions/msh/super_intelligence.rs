// Complete Aura: freeze qualification at upkeep; the upkeep player remains active through resolution.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::When {
            guard: StepGuard::AttachedControllerTurn,
            event: &TriggerCondition::EACH_UPKEEP,
        },
        &[Instruction::Draw(PlayerSet::Active, AmountValue::Fixed(1))],
    )],
    ..CardRules::EMPTY
};
