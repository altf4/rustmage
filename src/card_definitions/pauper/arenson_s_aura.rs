pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                    kinds: ENCHANTMENT_KIND,
                    ..SacrificeFilter::ANY
                })),
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White]))
            },
            one(TargetRule::ENCHANTMENT),
            &[Instruction::DESTROY],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Blue; 2])),
            one(TargetRule::spell(ENCHANTMENT_KIND)),
            &[Instruction::Counter],
        ),
    ],
    ..CardRules::EMPTY
};
