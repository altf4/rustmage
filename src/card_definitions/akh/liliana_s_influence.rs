// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::PutFilteredCounters {
                filter: CountFilter {
                    zone: CountZone::Battlefield,
                    relation: 1,
                    kind: 1,
                    exclude: 0,
                    subtype: None,
                    basic: false,
                    other: false,
                    cards_only: false,
                },
                kind: CounterKind::MinusOne,
                amount: 1,
            },
            Instruction::SearchLibraryAndOrGraveyardToHand(SearchFilter::Name(
                "Liliana, Death Wielder",
            )),
        ],
    ),
    ..CardRules::EMPTY
};
