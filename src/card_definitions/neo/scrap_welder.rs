const ARTIFACT: TargetRule = TargetRule::in_your_graveyard(ARTIFACT_KIND);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::SacrificeManaValue { value: None },
                filter: SacrificeFilter::ARTIFACT,
            }),
            ..ActivationCost::TAP
        },
        one(TargetRule::ManaValueLessThanX {
            base: &ARTIFACT,
            x: None,
        }),
        &[
            Instruction::ActivationNonmanaX,
            Instruction::CaptureEntryResult,
            Instruction::return_targets(ReturnSpec::OWNER),
            Instruction::GrantEntryResultKeywords {
                keywords: Keywords::HASTE,
                permanent: false,
            },
        ],
    )],
    ..CardRules::EMPTY
};
