pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::CREATURE), &[Instruction::damage(4)]),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Surge {
            mana: ManaCost::with_symbols(1, &[ChoiceColor::Red]),
            x_symbols: 0,
        }],
    }],
    ..CardRules::EMPTY
};
