pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White]))
        },
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::CREATURE),
            TargetSpec::one(TargetRule::OPPONENT),
        ]),
        &[
            Instruction::PreventNextDamageToTarget {
                amount: AmountValue::Fixed(2),
            },
            Instruction::SelectGroup(1),
            Instruction::may_for(PlayerSet::Targeted, 1),
            Instruction::Draw(PlayerSet::Targeted, AmountValue::Fixed(1)),
        ],
    )],
    ..CardRules::EMPTY
};
