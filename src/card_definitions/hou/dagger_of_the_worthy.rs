const STATIC: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[
        StaticAbilityFragment::attachment_stats(2, 0),
        StaticAbilityFragment::AttachmentTrigger(0),
    ],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: STATIC,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::SelfBecomesBlocked),
        &[Instruction::LoseLife(
            PlayerSet::EventPlayer,
            AmountValue::Fixed(1),
        )],
    )],
    activated: &[ActivatedAbility::equip(generic(2))],
    ..CardRules::EMPTY
};
