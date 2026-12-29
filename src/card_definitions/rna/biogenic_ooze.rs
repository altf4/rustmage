pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(
            Card::from_catalogue_id(11423),
            1,
        )]),
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_END_STEP,
            &[Instruction::PutControlledPermanentCounterBatchWithOthers {
                all: &[(
                    ControlledPermanentFilter {
                        subtype: Some("Ooze"),
                        ..ControlledPermanentFilter::ANY
                    },
                    CounterKind::PlusOne,
                    1,
                )],
                other: &[],
            }],
        ),
    ],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Green; 3])),
        &[Instruction::create_tokens(
            Card::from_catalogue_id(11423),
            1,
        )],
    )],
    ..CardRules::EMPTY
};
