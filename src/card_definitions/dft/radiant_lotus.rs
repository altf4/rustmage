// Direct typed behavior from complete Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::SacrificeRange { minimum: 1 },
                filter: SacrificeFilter::ARTIFACT,
            }),
            ..ActivationCost::TAP
        },
        one(TargetRule::PLAYER),
        &[Instruction::AddManaScaled {
            players: PlayerSet::Targeted,
            unit: ManaUnit::AnyColor,
            amount: AmountValue::Multiple {
                value: &AmountValue::PaidAdditionalCostCount,
                factor: 3,
            },
            quality: &ManaQuality::ORDINARY,
        }],
    )],
    ..CardRules::EMPTY
};
