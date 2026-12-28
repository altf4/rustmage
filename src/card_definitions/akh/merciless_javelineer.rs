// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 2,
            colored: [0, 0, 0, 0, 0, 0],
            mana_component: true,

            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::Discard,
                filter: SacrificeFilter {
                    keywords: Keywords::NONE,
                    source_only: false,
                    kinds: 0,
                    nonland: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
            }),
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::Creature),
        program: &[
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::MinusOne,
                amount: 1,
            },
            Instruction::PreventTargetsBlockingThisTurn,
        ],
        cycling: false,
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
