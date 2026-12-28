pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Draw(PlayerSet::Controller, 2)],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::sacrifice(SacrificeFilter {
            kinds: 3,
            ..SacrificeFilter::ANY
        })),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
