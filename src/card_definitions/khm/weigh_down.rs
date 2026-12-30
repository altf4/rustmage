pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, -3, -3)],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::ExileGraveyardCards(1),
            filter: SacrificeFilter::CREATURE,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
