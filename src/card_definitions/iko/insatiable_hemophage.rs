pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::MUTATE.union(Keywords::DEATHTOUCH),
    extras: &CardExtras {
        mutate: Some(&MutateSpec {
            costs: &[ManaCost::with_symbols(2, &[ChoiceColor::Black])],
            from_graveyard: false,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfMutates,
        &[Instruction::DrainLife {
            amount: AmountValue::SourceMutations,
            gain: DrainGain::SameAmount,
        }],
    )],
    ..CardRules::EMPTY
};
