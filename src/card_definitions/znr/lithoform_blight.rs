const LAND_TAP: ActivatedAbility = ActivatedAbility {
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
    cycling: false,
    exhaust: false,
    sorcery: false,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(object(2))),
    aura: Some(AuraSpec {
        kinds: 2,
        relation: -1,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    activated: &[
        LAND_TAP,
        ActivatedAbility {
            cost: ActivationCost {
                life: 1,
                ..LAND_TAP.cost
            },
            program: &[Instruction::AddMana(ManaProduction::any_color(1))],
            ..LAND_TAP
        },
    ],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::ClearAttachedLandSubtypes,
            StaticAbilityFragment::RemoveAttachedAbilities,
            StaticAbilityFragment::AttachmentManaActivation(0),
            StaticAbilityFragment::AttachmentManaActivation(1),
        ],
    }],
    ..CardRules::EMPTY
};
