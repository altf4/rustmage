pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may(1),
        Instruction::SearchGraveyardHandAndOrLibraryAttachedToSource(SearchFilter::Subtype("Rune")),
    ])],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(1, 1)],
    }],
    activated: &[ActivatedAbility::equip(generic(2))],
    ..CardRules::EMPTY
};
