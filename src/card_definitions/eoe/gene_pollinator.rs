// Typed behavior from the pinned Oracle and complete XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::TapPermanents(1),
                filter: SacrificeFilter {
                    other: true,
                    ..SacrificeFilter::ANY
                },
            }),
            ..ActivationCost::TAP
        },
        &[Instruction::AddMana(ManaProduction::any_color(1))],
    )],
    ..CardRules::EMPTY
};
