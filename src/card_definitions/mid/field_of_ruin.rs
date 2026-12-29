pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(generic(2))
            },
            one(TargetRule::Filtered {
                base: &TargetRule::opposing_permanent(LAND_KIND),
                predicate: &TargetPredicate::Nonbasic,
            }),
            &[
                Instruction::DESTROY,
                Instruction::EachPlayerSearchesForBasicLand,
            ],
        ),
    ],
    ..CardRules::EMPTY
};
