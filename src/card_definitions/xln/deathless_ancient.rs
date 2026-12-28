const ABILITY: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    cycling: false,
    once_per_turn: false,
    exhaust: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        cost: ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::TapPermanents(3),
                filter: SacrificeFilter {
                    keywords: Keywords::NONE,
                    source_only: false,
                    kinds: 0,
                    nonland: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: Some("Vampire"),
                },
            }),
            ..ActivationCost::ZERO
        },
        program: &[Instruction::ReturnSourceToHand(TargetZone::Graveyard)],
        ..ABILITY
    }],
    ..CardRules::EMPTY
};
