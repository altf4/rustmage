pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ArrangeLibrary {
                player: PlayerSet::Controller,
                operation: LibraryArrangement::Scry,
                amount: AmountValue::Stat(StatValue::GreatestManaValue(CountFilter::controlled(0))),
            },
            Instruction::draw(3),
        ],
    ),
    ..CardRules::EMPTY
};
