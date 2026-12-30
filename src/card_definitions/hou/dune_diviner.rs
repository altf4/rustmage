// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::TapPermanents(1),
                filter: SacrificeFilter {
                    subtype: Some("Desert"),
                    ..SacrificeFilter::LAND
                },
            }),
            ..ActivationCost::mana(generic(1))
        },
        &[Instruction::gain_life(1)],
    )],
    ..CardRules::EMPTY
};
