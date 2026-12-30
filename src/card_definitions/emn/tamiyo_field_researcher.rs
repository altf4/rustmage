pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::up_to(2, TargetRule::CREATURE),
            &[Instruction::DelayTargetEvent {
                event: DelayedTargetEvent::CombatDamageUntilControllerNextTurn,
                ability: 0,
            }],
        ),
        ActivatedAbility::loyalty(
            -2,
            TargetPlan::up_to(2, TargetRule::NONLAND_PERMANENT),
            &[
                Instruction::Tap(Subject::Targets),
                Instruction::PreventNextControllerUntap(Subject::Targets),
            ],
        ),
        ActivatedAbility::loyalty(
            -7,
            TargetPlan::NONE,
            &[
                Instruction::draw(3),
                Instruction::CreateEmblem(Card::from_catalogue_id(18022)),
            ],
        ),
    ],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::DelayedTargetEvent,
        &[Instruction::draw(1)],
    )],
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
