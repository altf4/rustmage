pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ProhibitBlocksWithColorsThisTurn(
            colors::WHITE | colors::GREEN,
        )],
    ),
    extras: &CardExtras {
        flashback_additional: Some(AdditionalCost {
            kind: EffectChoiceKind::PayLife(3),
            filter: SacrificeFilter::ANY,
        }),
        flashback_cost: Some(ManaCost::with_symbols(1, &[ChoiceColor::Red])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
