// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    triggers: &[
        ImpendingSpec::END_STEP,
        TriggeredAbility::untargeted(
            TriggerCondition::SelfEntersOrAttacks,
            &[Instruction::create_tapped_tokens(
                Card::from_catalogue_id(5677),
                1,
            )],
        ),
    ],
    extras: &CardExtras {
        impending: Some(ImpendingSpec {
            cost: ManaCost::with_symbols(1, &[ChoiceColor::Green; 2]),
            time_counters: 4,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
