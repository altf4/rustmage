pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Green]))
        },
        &[
            Instruction::CaptureSearchResult,
            Instruction::SearchCreatureExactManaValueWithoutShuffle(
                AmountValue::SourceCounterQuantity(CounterKind::Harmony),
            ),
            Instruction::IfSearchedCardLegendary { skip: 1 },
            Instruction::create_tokens(Card::from_catalogue_id(5302), 1),
            Instruction::ShuffleAfterSearches,
        ],
    )],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[
            Instruction::may(1),
            Instruction::put_counters(Subject::Source, CounterKind::Harmony, 1),
        ],
    )],
    ..CardRules::EMPTY
};
