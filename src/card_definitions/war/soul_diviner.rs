// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::RemoveOnePermanentCounter {
                    bearer_kinds: CREATURE_KIND | LAND_KIND | ARTIFACT_KIND | PLANESWALKER_KIND,
                },
                filter: SacrificeFilter::ANY,
            }),
            ..ActivationCost::TAP
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
