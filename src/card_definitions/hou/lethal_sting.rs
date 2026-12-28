pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Creature), &[Instruction::Destroy]),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::BlightCost(1),
            filter: SacrificeFilter::CREATURE,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
