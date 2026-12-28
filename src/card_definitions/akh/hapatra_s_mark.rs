// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::creature_you_control()),
        &[
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HEXPROOF,
            },
            Instruction::RemoveCountersOfKindScaled {
                subject: Subject::Targets,
                kind: CounterKind::MinusOne,
                amount: AmountValue::TargetPermanentStat {
                    group: 0,
                    value: StatValue::SourceCounters(CounterKind::MinusOne),
                },
            },
        ],
    ),
    ..CardRules::EMPTY
};
