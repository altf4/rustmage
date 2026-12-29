pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::SPELL), &[Instruction::Counter]),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::TargetCostReduction(
            TargetSpellReduction {
                rule: TargetRule::spell(INSTANT_OR_SORCERY),
                discount: ManaCost::with_symbols(1, &[ChoiceColor::Blue]),
            },
        )],
    }],
    ..CardRules::EMPTY
};
