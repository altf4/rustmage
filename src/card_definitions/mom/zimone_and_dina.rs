const DRAW: Instruction = Instruction::Draw(PlayerSet::Controller, 1);
const LAND: Instruction = Instruction::MayPutHandLand {
    tapped: true,
    skip: 0,
};

const ACTIVATION: ActivatedAbility = ActivatedAbility {
    exhaust: false,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CardDrawn {
            relation: CastRelation::You,
            ordinal: Some(2),
        },
        targets: one(TargetRule::Player {
            opponent_only: true,
        }),
        program: &[
            Instruction::LoseLife(PlayerSet::Targeted, 2),
            Instruction::GainLife(PlayerSet::Controller, 2),
        ],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::Sacrifice,
                filter: SacrificeFilter {
                    keywords: Keywords::NONE,
                    source_only: false,
                    kinds: 1,
                    nonland: false,
                    other: true,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
            }),
            ..ActivationCost::ZERO
        },
        program: &[
            DRAW,
            LAND,
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::CONTROLLER_LANDS),
                minimum: 8,
                skip: 2,
            },
            DRAW,
            LAND,
        ],
        ..ACTIVATION
    }],
    ..CardRules::EMPTY
};
