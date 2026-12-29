pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule::YOUR_CREATURE_DIES),
            &[Instruction::ChooseObjects {
                kind: EffectChoiceKind::ExileControlledLinked,
                players: PlayerSet::Opponent,
                filter: SacrificeFilter::CREATURE,
                amount: AmountValue::Fixed(1),
                optional_skip: None,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::AnyPlayerControlsNoCreatures,
                event: &TriggerCondition::YOUR_END_STEP,
            },
            &[
                Instruction::SacrificeSource,
                Instruction::ChooseLinkedCreatureReturnWithCounters(2),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
