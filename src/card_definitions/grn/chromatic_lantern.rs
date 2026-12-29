pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::TAP_ANY_COLOR],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::tap_mana(
            ManaRecipients::Controlled(LAND_KIND),
            ManaProduction::any_color(1),
        )],
    }],
    ..CardRules::EMPTY
};
