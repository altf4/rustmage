pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(object(1 | PLANESWALKER_KIND)), &[Instruction::DESTROY]),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::SacrificeOrDiscard { nonland: false },
            filter: SacrificeFilter::CREATURE,
        }),

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
