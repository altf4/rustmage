pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Emerge(ManaCost::with_symbols(
            5,
            &[ChoiceColor::Blue],
        ))],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfCast,
        &[Instruction::Draw(
            PlayerSet::Controller,
            AmountValue::Fixed(1),
        )],
    )],
    ..CardRules::EMPTY
};
