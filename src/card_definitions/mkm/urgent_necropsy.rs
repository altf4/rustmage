pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::up_to(1, TargetRule::ARTIFACT),
            TargetSpec::up_to(1, TargetRule::CREATURE),
            TargetSpec::up_to(1, TargetRule::ENCHANTMENT),
            TargetSpec::up_to(1, TargetRule::PLANESWALKER),
        ]),
        &[Instruction::all_targets(TargetMove::Destroy {
            regenerate: true,
        })],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::CollectEvidenceForTargetManaValue,
            filter: SacrificeFilter::ANY,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
