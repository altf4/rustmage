// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                    kinds: ARTIFACT_KIND,
                    ..SacrificeFilter::OTHER_CREATURE
                })),
                tap: true,
                ..ActivationCost::mana(generic(2))
            },
            &[Instruction::SearchSacrificedManaValue {
                kinds: ARTIFACT_KIND,
                increment: 1,
            }],
        )
    }],
    ..CardRules::EMPTY
};
