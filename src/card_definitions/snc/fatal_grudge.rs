pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::OpponentsSacrificeMatchingPaidCardTypes,
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::sacrifice(SacrificeFilter {
            nonland: true,
            ..SacrificeFilter::ANY
        })),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
