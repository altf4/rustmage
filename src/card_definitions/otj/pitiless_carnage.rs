// Complete typed behavior from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::MaySacrificeAnyNumber(SacrificeFilter::ANY),
            Instruction::Draw(PlayerSet::Controller, AmountValue::MovedCount),
        ],
    ),
    extras: &CardExtras {
        plot_cost: Some(ManaCost {
            colored: [0, 0, 2, 0, 0, 0],
            generic: 1,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
