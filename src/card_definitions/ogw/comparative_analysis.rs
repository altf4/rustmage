pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::Draw(
            PlayerSet::Targeted,
            AmountValue::Fixed(2),
        )],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Surge {
            mana: ManaCost::with_symbols(2, &[ChoiceColor::Blue]),
            x_symbols: 0,
        }],
    }],
    ..CardRules::EMPTY
};
