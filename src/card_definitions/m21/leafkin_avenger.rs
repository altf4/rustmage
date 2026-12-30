pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    activated: &[
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::ChoiceStat {
            colors: colors::GREEN,
            amount: &StatValue::ControlledCreaturePowerAtLeast {
                minimum: 4,
                other: false,
            },
        })]),
        ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(7, &[ChoiceColor::Red])),
            one(TargetRule::Union(&[
                TargetRule::PLAYER,
                TargetRule::PLANESWALKER,
            ])),
            &[Instruction::damage_amount(AmountValue::SourcePower)],
        ),
    ],
    ..CardRules::EMPTY
};
