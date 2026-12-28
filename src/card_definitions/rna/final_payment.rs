pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Creature), &[Instruction::Destroy]),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::SacrificeOrLife(5),
            filter: SacrificeFilter {
                kinds: 1 | 32,
                ..SacrificeFilter::ANY
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
