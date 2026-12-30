pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::CREATURE_OR_PLANESWALKER),
        program: &[
            Instruction::may_pay(
                &[ResolutionCost {
                    mana: ManaCost::with_symbols(1, &[ChoiceColor::Red]),
                    objects: Some(ResolutionObjectCost {
                        cost: AdditionalCost::DISCARD,
                        count: 1,
                    }),
                    ..ResolutionCost::FREE
                }],
                1,
            ),
            Instruction::damage_amount(AmountValue::PaidDiscardManaValue),
        ],
    }],
    ..CardRules::EMPTY
};
