pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(object(1 | 64)), &[Instruction::Destroy]),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::SacrificeOrDiscard { nonland: false },
            filter: SacrificeFilter::CREATURE,
        }),

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
