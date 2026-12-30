pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::Subtype("Forest"),
            1,
        ))],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfAlternativeRevealHand {
            mana: ManaCost::ZERO,
            excluded_kinds: LAND_KIND,
        }],
    }],
    ..CardRules::EMPTY
};
