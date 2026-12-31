pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LifeGained {
            first_only: false,
            own_turn: false,
        },
        targets: one(TargetRule::CREATURE),
        program: &[
            Instruction::may_pay(&[ResolutionCost::mana(ManaCost::WHITE)], 1),
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
        ],
    }],
    ..CardRules::EMPTY
};
