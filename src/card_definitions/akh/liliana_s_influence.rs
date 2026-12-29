// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::put_group_counters(
                BattlefieldGroup::OPPOSING_CREATURES,
                CounterKind::MinusOne,
                1,
            ),
            Instruction::SearchLibraryAndOrGraveyardToHand(SearchFilter::Name(
                "Liliana, Death Wielder",
            )),
        ],
    ),
    ..CardRules::EMPTY
};
