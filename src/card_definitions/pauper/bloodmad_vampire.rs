pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 1),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
            targets: TargetPlan::NONE,
            program: &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::Madness,
            targets: TargetPlan::NONE,
            program: &[Instruction::OfferMadnessCast(ManaCost {
                generic: 1,
                colored: [0, 0, 0, 1, 0, 0],
            })],
        },
    ],
    ..CardRules::EMPTY
};
