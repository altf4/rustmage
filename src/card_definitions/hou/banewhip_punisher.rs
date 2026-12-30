pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::CREATURE),
        program: &[
            Instruction::may(1),
            Instruction::put_counters(Subject::Targets, CounterKind::MinusOne, 1),
        ],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::BLACK).with_self_sacrifice(),
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::HasCounter(CounterKind::MinusOne),
        }),
        &[Instruction::DESTROY],
    )],
    ..CardRules::EMPTY
};
