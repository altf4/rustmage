// Directly authored from full pinned Oracle, XMage and search/cycling helpers.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::enters_you(EntryPredicate::subtypes(&["Mountain"])),
        &[
            Instruction::put_counters(Subject::Source, CounterKind::Quest, 1),
            Instruction::If {
                guard: StepGuard::at_least(StatValue::SourceCounters(CounterKind::Quest), 6),
                skip: 2,
            },
            Instruction::SacrificeSourceOrSkip { skip: 1 },
            Instruction::SearchHandAndOrLibrary(SearchFilter::Subtype("Dragon")),
        ],
    )],
    activated: &[ActivatedAbility::cycling_with(
        generic(2),
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::AllOf(&[SearchFilter::Land, SearchFilter::Subtype("Mountain")]),
            1,
        ))],
    )],
    ..CardRules::EMPTY
};
