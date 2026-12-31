pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(3, 2)],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::enters_you(EntryPredicate::LegendaryCreature),
        &[
            Instruction::may(1),
            Instruction::AttachSourceTo(AttachmentRecipient::Entering),
        ],
    )],
    activated: &[ActivatedAbility::equip(generic(4))],
    ..CardRules::EMPTY
};
