pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    keywords: Keywords::TRAMPLE.union(Keywords::HASTE),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Emerge(ManaCost::with_symbols(
            6,
            &[ChoiceColor::Green, ChoiceColor::Green, ChoiceColor::Green],
        ))],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfCast,
        &[Instruction::affect_group(
            BattlefieldGroup::YOUR_CREATURES,
            BattlefieldGroupEffect::Modify {
                power: 2,
                toughness: 2,
                amount: AmountValue::Fixed(1),
                keywords: Keywords::TRAMPLE,
            },
        )],
    )],
    ..CardRules::EMPTY
};
