const fn optional(kinds: u16) -> TargetSpec {
    TargetSpec {
        rule: object(kinds),
        min: 0,
        max: 1,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[optional(16), optional(1), optional(32), optional(64)]),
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
