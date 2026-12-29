const ARTIFACT: TargetRule = TargetRule::in_your_graveyard(ARTIFACT_KIND);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        sorcery: false,
        exhaust: false,
        cycling: false,
        once_per_turn: false,
        cost: ActivationCost {
            tap: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::SacrificeManaValue { value: None },
                filter: SacrificeFilter::ARTIFACT,
            }),
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::ManaValueLessThanX {
            base: &ARTIFACT,
            x: None,
        }),
        program: &[
            Instruction::ActivationNonmanaX,
            Instruction::CaptureEntryResult,
            Instruction::return_targets(ReturnSpec::OWNER),
            Instruction::GrantEntryResultKeywords {
                keywords: Keywords::HASTE,
                permanent: false,
            },
        ],
    }],
    ..CardRules::EMPTY
};
