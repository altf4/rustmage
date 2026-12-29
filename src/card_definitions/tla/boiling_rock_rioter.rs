// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::attacks(&[Instruction::AddCombatRed(AmountValue::Fixed(1))]),
        TriggeredAbility::attacks(&[Instruction::CastOneOwnedLinkedPaid(CastFilter::Subtype(
            "Ally",
        ))]),
    ],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::TapPermanents(1),
                filter: SacrificeFilter {
                    subtype: Some("Ally"),
                    ..SacrificeFilter::ANY
                },
            }),
            ..ActivationCost::ZERO
        },
        one(TargetRule::graveyard(0, TargetRelation::Any)),
        &[Instruction::EXILE_LINKED],
    )],
    ..CardRules::EMPTY
};
