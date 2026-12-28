pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::create_tapped_tokens(Card(6972), 2),
            Instruction::IfSacrificedLegendary { skip: 1 },
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::sacrifice(SacrificeFilter::ARTIFACT)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
