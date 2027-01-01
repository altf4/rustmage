pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEnters,
        &[
            Instruction::BecomeCreatureAura,
            Instruction::CaptureEntryResult,
            Instruction::ManifestLibraryTop,
            Instruction::AttachSourceAuraTo(AttachmentRecipient::EntryResult),
        ],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentKeywords(
            Keywords::FLYING.union(Keywords::LIFELINK),
        )],
    }],
    ..CardRules::EMPTY
};
