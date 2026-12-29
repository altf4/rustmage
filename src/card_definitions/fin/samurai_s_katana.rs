pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::JobSelect {
        token: Card(5328),
    }])],
    activated: &[ActivatedAbility::equip(generic(5))],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::AttachedSubtype("Samurai"),
            StaticAbilityFragment::attachment_stats(2, 2),
            StaticAbilityFragment::AttachmentKeywords(Keywords::HASTE.union(Keywords::TRAMPLE)),
        ],
    }],
    ..CardRules::EMPTY
};
