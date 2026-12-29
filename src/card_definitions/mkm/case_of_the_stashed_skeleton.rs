pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::CreateTokensThenSuspect {
            token: Card(5681),
            amount: 1,
        }]),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::SourceUnsolved(&StepGuard::at_most(
                    StatValue::ControlledSuspectedSubtype("Skeleton"),
                    0,
                )),
                event: &TriggerCondition::YOUR_END_STEP,
            },
            &[Instruction::SolveSource],
        ),
    ],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::SourceSolved,
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
            },
            &[Instruction::search_required(SearchSpec {
                filter: SearchFilter::Any,
                maximum: 1,
                destination: SearchDestination::Hand,
                tapped: false,
                reveal: false,
            })],
        )
    }],
    ..CardRules::EMPTY
};
