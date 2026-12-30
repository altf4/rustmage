pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(2, TargetRule::CREATURE),
        &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::SearchLibraryAndOrGraveyardToHand(SearchFilter::Name(
                "Basri, Devoted Paladin",
            )),
        ],
    ),
    ..CardRules::EMPTY
};
