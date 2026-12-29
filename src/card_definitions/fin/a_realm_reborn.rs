const MANA_GRANT: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::tap_mana(
        ManaRecipients::OtherControlled,
        ManaProduction::any_color(1),
    )],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: MANA_GRANT,
    ..CardRules::EMPTY
};
