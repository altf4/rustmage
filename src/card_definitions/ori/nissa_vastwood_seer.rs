pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::may(1),
            Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::AllOf(&[SearchFilter::BasicLand, SearchFilter::Subtype("Forest")]),
                1,
            )),
        ]),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::at_least(StatValue::CONTROLLER_LANDS, 7),
                event: &TriggerCondition::LANDFALL,
            },
            &[Instruction::ExileBattlefieldSourceReturn {
                transformed: true,
                under_owner: true,
            }],
        ),
    ],
    extras: &CardExtras::TRANSFORMING,
    ..CardRules::EMPTY
};
