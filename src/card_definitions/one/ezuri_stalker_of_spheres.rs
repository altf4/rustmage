pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::MayPayMana {
                cost: generic(3),
                skip: 1,
            },
            Instruction::Proliferate(AmountValue::Fixed(2)),
        ]),
        TriggeredAbility::untargeted(
            TriggerCondition::Proliferated(CastRelation::You),
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
