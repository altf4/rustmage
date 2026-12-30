pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::SPELL), &[Instruction::Counter]),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::ReturnToHand,
            filter: SacrificeFilter::ANY,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
