const fn sacrifice_land(subtype: &'static str) -> AdditionalCost {
    AdditionalCost {
        kind: EffectChoiceKind::Sacrifice,
        filter: SacrificeFilter {
            subtype: Some(subtype),
            ..SacrificeFilter::LAND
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
            program: &[Instruction::gain_life(1), Instruction::draw(1)],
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
                rule: TargetRule::graveyard(0, TargetRelation::Opponent),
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
