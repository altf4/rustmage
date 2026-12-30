pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::attacks(&[Instruction::Mobilize {
        token: Card(5255),
        amount: AmountValue::Fixed(2),
    }])],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::StaticCastRestriction(1)],
    }],
    ..CardRules::EMPTY
};
