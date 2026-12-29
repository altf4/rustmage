pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::TAP_GREEN],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::TapMana {
            recipients: ManaRecipients::Source,
            condition: Some(StatValue::SourceModified),
            production: ManaProduction::colored(ChoiceColor::Green, 2),
        }],
    }],
    ..CardRules::EMPTY
};
