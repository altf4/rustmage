const LOYALTY: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
};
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
        ActivatedAbility {
            cost: ActivationCost::loyalty(1),
            program: &[Instruction::ScheduleTurnTrigger {
                event: TurnCallbackEvent::ControlledCreatureCombatDamagePlayerCohort(
                    Keywords::NONE,
                ),
                ability: 0,
                once: false,
            }],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-2),
            program: &[Instruction::create_tokens(ILLUSION, 1)],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-5),
            program: &[Instruction::CreateNonlegendaryCopyTokens {
                subject: Subject::Source,
                amount: 2,
            }],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
