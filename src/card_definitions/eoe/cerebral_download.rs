pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ArrangeLibrary {
                player: PlayerSet::Controller,
                operation: LibraryArrangement::Surveil,
                amount: AmountValue::Stat(StatValue::Count(CountFilter::controlled(16))),
            },
            Instruction::draw(3),
        ],
    ),
    ..CardRules::EMPTY
};
