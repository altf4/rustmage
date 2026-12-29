pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::NONLAND_PERMANENT), &[Instruction::EXILE]),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(
            2,
            &[ChoiceColor::White, ChoiceColor::Black],
        )),
        additional_cost: Some(AdditionalCost::sacrifice(SacrificeFilter {
            nonland: true,
            ..SacrificeFilter::ANY
        })),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
