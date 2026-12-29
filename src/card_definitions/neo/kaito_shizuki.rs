pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::SourceEnteredThisTurn(true),
            event: &TriggerCondition::YOUR_END_STEP,
        },
        &[Instruction::PhaseOut(Subject::Source)],
    )],
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(1),
                &[
                    Instruction::draw(1),
                    Instruction::If {
                        guard: StepGuard::at_most(StatValue::DeclaredAttackersThisTurn, 0),
                        skip: 1,
                    },
                    Instruction::discard(1),
                ],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-2),
                &[Instruction::create_tokens(Card(7494), 1)],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-7),
                &[Instruction::CreateEmblem(Card(7507))],
            )
        },
    ],
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
