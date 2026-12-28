pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayMana {
                cost: ManaCost {
                    generic: 1,
                    colored: [0, 0, 0, 0, 1, 0],
                },
                skip: 1,
            },
            Instruction::CreateTokensAttacking {
                token: Card(15989),
                amount: AmountValue::Fixed(1),
                tapped: true,
            },
        ],
    }],
    ..CardRules::EMPTY
};
