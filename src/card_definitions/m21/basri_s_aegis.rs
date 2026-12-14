pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Creature,
            min: 0,
            max: 2,
        }),
        &[
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: 1,
            },
            Instruction::SearchLibraryAndOrGraveyardToHand(SearchFilter::Name(
                "Basri, Devoted Paladin",
            )),
        ],
    ),
    ..CardRules::EMPTY
};
