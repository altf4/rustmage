// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::your_permanent(LAND_KIND)),
        &[
            Instruction::RememberCount(AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Forest"),
                ..CountFilter::controlled(LAND_KIND)
            }))),
            Instruction::AnimateEarthbendTargets,
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: AmountValue::RememberedCount,
            },
            Instruction::RegisterEarthbendReturn,
        ],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost {
            colored: [0, 0, 0, 0, 1, 0],
            generic: 5,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
