pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    extras: &CardExtras {
        transforming_double_face: true,
        bound_face: Some(DayNight::Day),
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Ward,
            targets: TargetPlan::NONE,
            program: &[Instruction::CounterRelatedUnlessDiscard],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfEntersOrAttacks,
            targets: TargetPlan::up_to(1, TargetRule::graveyard(0, TargetRelation::Any)),
            program: &[
                Instruction::exile_counted(CREATURE_KIND),
                Instruction::LoseLife(PlayerSet::Opponent, AmountValue::MovedCount),
                Instruction::GainLife(PlayerSet::Controller, AmountValue::MovedCount),
            ],
        },
    ],
    ..CardRules::EMPTY
};
