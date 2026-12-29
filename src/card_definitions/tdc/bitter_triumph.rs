// Candidate typed behavior; completion remains gated on cost-engine validation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(object(1 | PLANESWALKER_KIND)), &[Instruction::DESTROY]),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::DiscardOrLife(3),
            filter: SacrificeFilter::ANY,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
