pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::create_tokens(Card::from_catalogue_id(5709), 1)],
        ),
        ActivatedAbility::loyalty(
            -1,
            TargetPlan::NONE,
            &[Instruction::ExileTopChoosePlay {
                amount: AmountValue::Fixed(2),
                next_turn: false,
            }],
        ),
        ActivatedAbility::loyalty(
            -2,
            one(TargetRule::OPPOSING_CREATURE),
            &[Instruction::ScheduleAttackTriggerWithTargetThisTurn { ability: 0 }],
        ),
        ActivatedAbility::loyalty(
            -8,
            TargetPlan::NONE,
            &[Instruction::CreateEmblem(Card::from_catalogue_id(6982))],
        ),
    ],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::DelayedTargetEvent,
        &[Instruction::DamageToEventObject {
            amount: AmountValue::Stat(StatValue::AllAttackingCreatures),
            remember_subtype: None,
        }],
    )],
    ..CardRules::EMPTY
};
