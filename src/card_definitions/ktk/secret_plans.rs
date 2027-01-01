pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ControlledFaceDownCreatureBonus(
            Stats {
                power: 0,
                toughness: 1,
            },
        )],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::PermanentYouControlTurnedFaceUp,
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
