pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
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
        flashback_cost: Some(ManaCost::with_symbols(
            1,
            &[ChoiceColor::White, ChoiceColor::Blue],
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
