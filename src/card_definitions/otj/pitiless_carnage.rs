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
        plot_cost: Some(ManaCost::with_symbols(1, &[ChoiceColor::Black; 2])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
