pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::other_enters_you(EntryPredicate::CreatureManaValueAtLeast(5)),
        &[
            Instruction::may(1),
            Instruction::AttachSourceTo(AttachmentRecipient::Entering),
        ],
    )],
    activated: &[ActivatedAbility::equip(generic(5))],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(4, 4)],
    }],
    ..CardRules::EMPTY
};
