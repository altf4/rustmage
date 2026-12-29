// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::YOUR_CREATURE),
            TargetSpec::one(TargetRule::OPPOSING_CREATURE),
        ]),
        &[
            Instruction::FightForExcess {
                source: 0,
                recipient: 1,
            },
            Instruction::AddManaScaled {
                color: ChoiceColor::Red,
                amount: AmountValue::ExcessDamage,
            },
            Instruction::RetainManaColorThisTurn(ChoiceColor::Red),
        ],
    ),
    ..CardRules::EMPTY
};
