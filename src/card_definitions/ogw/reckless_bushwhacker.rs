pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::HASTE,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Surge {
            mana: ManaCost::with_symbols(1, &[ChoiceColor::Red]),
            x_symbols: 0,
        }],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfSurged,
        &[Instruction::affect_group(
            BattlefieldGroup::YOUR_OTHER_CREATURES,
            BattlefieldGroupEffect::Modify {
                power: 1,
                toughness: 0,
                amount: AmountValue::Fixed(1),
                keywords: Keywords::HASTE,
            },
        )],
    )],
    ..CardRules::EMPTY
};
