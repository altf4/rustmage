pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(generic(1)),
        one(TargetRule::ManaValueExactly {
            base: &TargetRule::Filtered {
                base: &TargetRule::ARTIFACT,
                predicate: &TargetPredicate::WithoutKinds(CREATURE_KIND),
            },
            amount: AmountValue::ChosenX,
            value: None,
        }),
        &[
            Instruction::ActivationXWithMinimum {
                symbols: 2,
                minimum: 0,
            },
            Instruction::DESTROY,
        ],
    )],
    ..CardRules::EMPTY
};
