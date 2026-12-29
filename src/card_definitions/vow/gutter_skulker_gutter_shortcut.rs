const SOLO: KeywordGrant =
    KeywordGrant::source(Keywords::CANT_BE_BLOCKED).when(StatValue::ATTACKING_ALONE);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    extras: &CardExtras {
        transforming_double_face: true,
        disturb_cost: Some(ManaCost::with_symbols(3, &[ChoiceColor::Blue])),
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::StaticRuleGrant(SOLO)],
    }],
    ..CardRules::EMPTY
};
