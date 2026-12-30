pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::CreatureFlashAndEntryCounterUntilNextTurn],
        ),
        ActivatedAbility::loyalty(
            -3,
            TargetPlan::NONE,
            &[Instruction::create_tokens(Card::from_catalogue_id(5412), 2)],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 4,
        bound_face: Some(DayNight::Day),
        ..CardExtras::TRANSFORMING
    },
    ..CardRules::EMPTY
};
