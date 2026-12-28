pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 1,
            colored: [0, 0, 1, 0, 0, 0],
            mana_component: true,
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        targets: one(TargetRule::Player {
            opponent_only: true,
        }),
        program: &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::ExileFromHand,
            players: PlayerSet::Targeted,
            filter: SacrificeFilter {
                kinds: 0,
                keywords: Keywords::NONE,
                other: false,
                source_only: false,
                nonland: false,
                tokens: None,
                subtype: None,
                artifact_enchantment_or_token: false,
            },
            amount: 2,
            optional_skip: None,
        }],
        sorcery: true,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
