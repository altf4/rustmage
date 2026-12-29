pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::AttachedSubtype("Pirate"),
            StaticAbilityFragment::AttachmentKeywords(Keywords::MENACE),
            StaticAbilityFragment::attachment_stats(2, 0),
        ],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesUnattachedFromPermanent,
        &[Instruction::destroy_permanent(Subject::Event)],
    )],
    activated: &[ActivatedAbility::equip(generic(1))],
    ..CardRules::EMPTY
};
