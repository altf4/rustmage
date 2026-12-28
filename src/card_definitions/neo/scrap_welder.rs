const ARTIFACT: TargetRule = TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 16,
    relation: 0,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};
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
            Instruction::ReturnTargets(ReturnSpec::OWNER),
            Instruction::GrantEntryResultKeywords {
                keywords: Keywords::HASTE,
                permanent: false,
            },
        ],
    }],
    ..CardRules::EMPTY
};
