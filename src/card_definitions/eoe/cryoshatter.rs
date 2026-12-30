const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::attachment_stats(-5, 0)],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: GROUPS,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::AttachedCreatureBecomesTapped,
            &[Instruction::destroy_permanent(Subject::Event)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::AttachedCreatureDamaged,
            &[Instruction::destroy_permanent(Subject::DamageRecipient)],
        ),
    ],
    ..CardRules::EMPTY
};
