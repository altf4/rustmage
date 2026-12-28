pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ProhibitBlocksWithColorsThisTurn(1 | 16)],
    ),
    extras: &CardExtras {
        flashback_additional: Some(AdditionalCost {
            kind: EffectChoiceKind::PayLife(3),
            filter: SacrificeFilter::ANY,
        }),
        flashback_cost: Some(ManaCost {
            generic: 1,
            colored: [0, 0, 0, 1, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
