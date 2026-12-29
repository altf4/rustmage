pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::CREATURE), &[Instruction::Exile]),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::FilteredCost {
                action: CostAction::TapPermanents(3),
                any: &[CostMatch::Color(ChoiceColor::White)],
            },
            filter: SacrificeFilter::CREATURE,
        }),
        flashback_cost: Some(ManaCost {
            generic: 5,
            colored: [1, 0, 0, 0, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
