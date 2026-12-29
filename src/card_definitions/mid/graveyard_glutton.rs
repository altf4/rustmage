pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    extras: &CardExtras {
        bound_face: Some(DayNight::Night),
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
            targets: TargetPlan::up_to(2, TargetRule::graveyard(0, TargetRelation::Any)),
            program: &[
                Instruction::exile_counted(CREATURE_KIND),
                Instruction::LoseLife(PlayerSet::Opponent, AmountValue::MovedCount),
                Instruction::GainLife(PlayerSet::Controller, AmountValue::MovedCount),
            ],
        },
    ],
    ..CardRules::EMPTY
};
