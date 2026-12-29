pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    entry: EntryTapped::Always,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfUntap(
            UntapRestriction::ControllerStepIf(StatValue::Count(CountFilter {
                subtype: Some("Reflection"),
                ..CountFilter::controlled(0)
            })),
        )],
    }],
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(10347),
        1,
    )])],
    ..CardRules::EMPTY
};
