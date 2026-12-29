const DESCEND_EIGHT: StepGuard = StepGuard::at_least(
    StatValue::Count(CountFilter::in_your_graveyard(PERMANENT_KINDS)),
    8,
);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::mill(PlayerSet::Controller, 2),
            Instruction::draw(2),
        ]),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: DESCEND_EIGHT,
                event: &TriggerCondition::YOUR_UPKEEP,
            },
            &[Instruction::TransformSource],
        ),
    ],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
