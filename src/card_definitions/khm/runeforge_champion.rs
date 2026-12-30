pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::SearchLibraryAndOrGraveyardToHand(SearchFilter::Subtype("Rune")),
    ])],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SubtypeSpellAlternativeManaCost {
            subtype: "Rune",
            cost: generic(1),
        }],
    }],
    ..CardRules::EMPTY
};
