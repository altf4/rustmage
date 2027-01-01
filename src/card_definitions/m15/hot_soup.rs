pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttachmentRule(
            Keywords::CANT_BE_BLOCKED,
        )],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::AttachedCreatureDamaged,
        &[Instruction::destroy_permanent(Subject::DamageRecipient)],
    )],
    activated: &[ActivatedAbility::equip(generic(3))],
    ..CardRules::EMPTY
};
