pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Draw(PlayerSet::Controller, 2)],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::SacrificeOrDiscard { nonland: false },
            filter: SacrificeFilter::ARTIFACT,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
