pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::AllLandsGainBasicType(
            BasicLandType::Swamp,
        )],
    }],
    ..CardRules::EMPTY
};
