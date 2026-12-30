pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::SPELL), &[Instruction::Counter]),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::FilteredCost {
                action: CostAction::Sacrifice,
                any: &[CostMatch::Color(ChoiceColor::Blue)],
            },
            filter: SacrificeFilter::ANY,
        }),

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
