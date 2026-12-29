// Direct typed behavior from complete pinned Oracle and XMage sources.
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::MustBeBlocked],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: GROUPS,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfDamaged,
        &[Instruction::AddRetainedManaScaled {
            color: 3,
            amount: AmountValue::DamageReceivedAmount,
            retention: ManaRetention::Turn,
        }],
    )],
    ..CardRules::EMPTY
};
