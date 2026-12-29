// Pinned XMage: formidable attack permission and sacrifice-paid artifact or
// enchantment removal are independent abilities.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::When {
            guard: StepGuard::at_least(StatValue::ControlledTotalCreaturePower, 8),
            event: &TriggerCondition::YouAttack,
        },
        &[Instruction::exile_and_play_this_turn(1)],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(generic(2)).with_self_sacrifice(),
        one(TargetRule::ARTIFACT_OR_ENCHANTMENT),
        &[Instruction::DESTROY],
    )],
    ..CardRules::EMPTY
};
