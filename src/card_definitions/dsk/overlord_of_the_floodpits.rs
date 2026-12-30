pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 3),
    keywords: Keywords::FLYING,
    triggers: &[
        ImpendingSpec::END_STEP,
        TriggeredAbility::untargeted(
            TriggerCondition::SelfEntersOrAttacks,
            &[Instruction::draw(2), Instruction::discard(1)],
        ),
    ],
    extras: &CardExtras {
        impending: Some(ImpendingSpec {
            cost: ManaCost::with_symbols(1, &[ChoiceColor::Blue; 2]),
            time_counters: 4,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
