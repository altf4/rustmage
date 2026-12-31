pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::RENOWN,
            &[
                Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
                Instruction::BecomeRenowned,
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::BecomesRenowned { source_only: true },
            &[
                Instruction::may(1),
                Instruction::search(SearchSpec::reveal_to_hand(
                    SearchFilter::Subtype("Equipment"),
                    1,
                )),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
