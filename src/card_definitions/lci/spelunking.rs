pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::draw(1),
        Instruction::PutHandLandWithLife {
            tapped: false,
            subtype: "Cave",
            life: 4,
        },
    ])],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControlledEntryUntapped(2)],
    }],
    ..CardRules::EMPTY
};
