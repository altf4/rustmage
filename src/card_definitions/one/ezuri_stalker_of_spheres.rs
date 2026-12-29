pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::may_pay(&[ResolutionCost::mana(generic(3))], 1),
            Instruction::Proliferate(AmountValue::Fixed(2)),
        ]),
        TriggeredAbility::untargeted(
            TriggerCondition::Proliferated(CastRelation::You),
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
