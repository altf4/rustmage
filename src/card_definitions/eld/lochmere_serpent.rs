const fn sacrifice_land(subtype: &'static str) -> AdditionalCost {
    AdditionalCost {
        kind: EffectChoiceKind::Sacrifice,
        filter: SacrificeFilter {
            kinds: 2,
            keywords: Keywords::NONE,
            nonland: false,
            source_only: false,
            other: false,
            subtype: Some(subtype),
            tokens: None,
            artifact_enchantment_or_token: false,
        },
    }
}

const ISLAND: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost {
        colored: [0, 1, 0, 0, 0, 0],
        mana_component: true,
        additional: Some(sacrifice_land("Island")),
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::GrantKeywords {
        subject: Subject::Source,
        keywords: Keywords::CANT_BE_BLOCKED,
    }],
    sorcery: false,
    once_per_turn: false,
    cycling: false,
    exhaust: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    keywords: Keywords::FLASH,
    activated: &[
        ISLAND,
        ActivatedAbility {
            cost: ActivationCost {
                colored: [0, 0, 1, 0, 0, 0],
                mana_component: true,
                additional: Some(sacrifice_land("Swamp")),
                ..ActivationCost::ZERO
            },
            program: &[
                Instruction::GainLife(PlayerSet::Controller, 1),
                Instruction::Draw(PlayerSet::Controller, 1),
            ],
            ..ISLAND
        },
        ActivatedAbility {
            origin: ActivationOrigin::Graveyard,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                colored: [0, 1, 1, 0, 0, 0],
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Object {
                    zone: TargetZone::Graveyard,
                    kinds: 0,
                    relation: 1,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                min: 5,
                max: 5,
            }),
            program: &[
                Instruction::Exile,
                Instruction::ReturnSourceToHand(TargetZone::Graveyard),
            ],
            sorcery: true,
            once_per_turn: false,
            cycling: false,
            exhaust: false,
        },
    ],
    ..CardRules::EMPTY
};
