const COLORLESS: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost {
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::AddMana(ManaProduction::Fixed([
        0, 0, 0, 0, 0, 1,
    ]))],
    sorcery: false,
    cycling: false,
    exhaust: false,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        COLORLESS,
        ActivatedAbility {
            cost: ActivationCost {
                life: 1,
                ..COLORLESS.cost
            },
            program: &[Instruction::AddMana(ManaProduction::Fixed([
                1, 0, 0, 0, 0, 0,
            ]))],
            ..COLORLESS
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 2,
                colored: [2, 0, 0, 0, 0, 0],
                mana_component: true,
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::Sacrifice,
                    filter: SacrificeFilter {
                        kinds: 0,
                        nonland: false,
                        other: false,
                        source_only: false,
                        keywords: Keywords::NONE,
                        tokens: None,
                        artifact_enchantment_or_token: false,
                        subtype: Some("Desert"),
                    },
                }),
                ..COLORLESS.cost
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::grow_creatures(CreatureSet::YOURS, 1, 1)],
            sorcery: true,
            ..COLORLESS
        },
    ],
    ..CardRules::EMPTY
};
