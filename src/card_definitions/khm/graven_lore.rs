pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ArrangeLibrary {
                player: PlayerSet::Controller,
                operation: LibraryArrangement::Scry,
                amount: AmountValue::SnowManaSpent,
            },
            Instruction::draw(3),
        ],
    ),
    extras: &CardExtras {
        snow: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
