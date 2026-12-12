pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::Nonlegendary,
        }),
        &[
            Instruction::CaptureEntryResult,
            Instruction::BlinkFollowingPublicMove { all_groups: false },
            Instruction::PutCountersOnOwnEntryResults {
                kind: CounterKind::PlusOne,
                amount: 1,
            },
            Instruction::TapOtherEntryResults,
        ],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost {
            generic: 1,
            colored: [1, 1, 0, 0, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
