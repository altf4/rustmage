pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::NoncreatureSpellCastLimit(
            std::num::NonZeroU64::new(1).unwrap(),
        )],
    }],
    ..CardRules::EMPTY
};
