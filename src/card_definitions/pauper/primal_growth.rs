pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfKicked { skip: 2 },
            Instruction::search(SearchSpec::to_battlefield(
                SearchFilter::BasicLand,
                2,
                false,
            )),
            Instruction::Skip(1),
            Instruction::search(SearchSpec::to_battlefield(
                SearchFilter::BasicLand,
                1,
                false,
            )),
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::ZERO),
        kicker_additional_cost: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
