pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::RemovePlayerCreatureKeywords {
            players: PlayerSet::Each,
            keywords: Keywords::FLYING,
        }],
    ),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::SacrificeSnowLand,
                filter: SacrificeFilter {
                    keywords: Keywords::NONE,
                    source_only: false,
                    kinds: 2,
                    nonland: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
            }),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnSourceToHand(TargetZone::Graveyard)],
        once_per_turn: false,
        sorcery: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
