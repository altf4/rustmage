pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    extras: &CardExtras {
        bound_face: Some(DayNight::Day),
        ..CardExtras::TRANSFORMING
    },
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Ward,
            &[Instruction::CounterRelatedUnlessDiscard { alternative: None }],
        ),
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
