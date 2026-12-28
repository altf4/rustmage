const TAP: ActivationCost = ActivationCost {
    tap: true,
    ..ActivationCost::ZERO
};

const TAP_ABILITY: ActivatedAbility = ActivatedAbility {
    cost: TAP,
    targets: TargetPlan::NONE,
    program: &[],
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    exhaust: false,
    sorcery: false,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility {
            program: &[Instruction::AddMana(ManaProduction::Fixed([
                0, 0, 0, 0, 0, 1,
            ]))],
            ..TAP_ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 2,
                mana_component: true,
                ..TAP
            },
            program: &[
                Instruction::Draw(PlayerSet::Controller, 1),
                Instruction::Discard(PlayerSet::Controller, 1),
            ],
            ..TAP_ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 4,
                mana_component: true,
                ..TAP
            },
            program: &[Instruction::Draw(PlayerSet::Controller, 1)],
            ..TAP_ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 6,
                mana_component: true,
                ..TAP
            },
            targets: one(TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 0,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            program: &[Instruction::ReturnAllTargetsToHand],
            ..TAP_ABILITY
        },
    ],
    ..CardRules::EMPTY
};
