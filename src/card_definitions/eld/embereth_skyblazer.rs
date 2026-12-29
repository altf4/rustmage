pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::FLYING).during_your_turn(),
        )],
    }],
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::MayPayMana {
            cost: ManaCost::with_symbols(2, &[ChoiceColor::Red]),
            skip: 1,
        },
        Instruction::affect_group(
            BattlefieldGroup::YOUR_CREATURES,
            BattlefieldGroupEffect::Modify {
                power: 1,
                toughness: 0,
                amount: AmountValue::Opponents,
                keywords: Keywords::NONE,
            },
        ),
    ])],
    ..CardRules::EMPTY
};
