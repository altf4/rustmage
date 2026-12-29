pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::YOUR_PERMANENTS,
                predicates: &[TargetPredicate::Subtype("Elemental")],
                effect: BattlefieldGroupEffect::Modify {
                    power: 2,
                    toughness: 0,
                    amount: AmountValue::Fixed(1),
                    keywords: Keywords::NONE,
                },
            }],
        ),
        ActivatedAbility::loyalty(
            -1,
            TargetPlan::NONE,
            &[Instruction::AddMana(ManaProduction::colored(
                ChoiceColor::Red,
                2,
            ))],
        ),
        ActivatedAbility::loyalty(-2, one(TargetRule::Any), &[Instruction::damage(2)]),
    ],
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
