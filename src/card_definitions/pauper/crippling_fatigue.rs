pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, -2, -2)],
    ),
    extras: &CardExtras {
        flashback_additional: Some(AdditionalCost {
            kind: EffectChoiceKind::PayLife(3),
            filter: SacrificeFilter::ANY,
        }),
        flashback_cost: Some(ManaCost::with_symbols(1, &[ChoiceColor::Black])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
