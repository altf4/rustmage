const SOLO: KeywordGrant =
    KeywordGrant::source(Keywords::CANT_BE_BLOCKED).when(StatValue::ATTACKING_ALONE);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    extras: &CardExtras {
        disturb_cost: Some(ManaCost::with_symbols(3, &[ChoiceColor::Blue])),
        ..CardExtras::TRANSFORMING
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::StaticRuleGrant(SOLO)],
    }],
    ..CardRules::EMPTY
};
