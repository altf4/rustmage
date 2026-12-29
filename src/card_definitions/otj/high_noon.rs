pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SpellCastLimit(1)],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Red]))
        },
        one(TargetRule::Any),
        &[Instruction::damage(5)],
    )],
    ..CardRules::EMPTY
};
