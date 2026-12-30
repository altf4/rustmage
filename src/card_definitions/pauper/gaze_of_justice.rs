pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::CREATURE), &[Instruction::EXILE]),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::FilteredCost {
                action: CostAction::TapPermanents(3),
                any: &[CostMatch::Color(ChoiceColor::White)],
            },
            filter: SacrificeFilter::CREATURE,
        }),
        flashback_cost: Some(ManaCost::with_symbols(5, &[ChoiceColor::White])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
