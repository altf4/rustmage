pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::GraveyardPermanentEntryProhibited,
            StaticAbilityFragment::NoncreatureGraveyardOrExileCastsProhibited,
        ],
    }],
    ..CardRules::EMPTY
};
