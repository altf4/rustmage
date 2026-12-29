pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::SPELL), &[Instruction::Counter]),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::TapPermanents(1),
            filter: SacrificeFilter::ARTIFACT,
        }),
        cost_alternatives: &[ManaCost {
            generic: 1,
            colored: [0, 2, 0, 0, 0, 0],
        }],
        mana_alternative_replaces_additional: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
