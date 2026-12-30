pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::CREATURE), &[Instruction::DESTROY]),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::SacrificeOrLife(5),
            filter: SacrificeFilter {
                kinds: CREATURE_KIND | ENCHANTMENT_KIND,
                ..SacrificeFilter::ANY
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
