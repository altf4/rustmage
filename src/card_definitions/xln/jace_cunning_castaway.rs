const ILLUSION: Card = Card::from_catalogue_id(17202);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::DelayedTargetEvent,
        &[Instruction::draw(1), Instruction::discard(1)],
    )],
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::ScheduleTurnTrigger {
                event: TurnCallbackEvent::ControlledCreatureCombatDamagePlayerCohort(
                    Keywords::NONE,
                ),
                ability: 0,
                once: false,
            }],
        ),
        ActivatedAbility::loyalty(
            -2,
            TargetPlan::NONE,
            &[Instruction::create_tokens(ILLUSION, 1)],
        ),
        ActivatedAbility::loyalty(
            -5,
            TargetPlan::NONE,
            &[Instruction::copy_tokens_with(
                Subject::Source,
                2,
                CopyExceptions {
                    remove_legendary: true,
                    ..CopyExceptions::NONE
                },
            )],
        ),
    ],
    ..CardRules::EMPTY
};
