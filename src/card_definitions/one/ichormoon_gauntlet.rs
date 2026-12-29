const LOYALTY: ActivatedAbility = ActivatedAbility {
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    exhaust: false,
    once_per_turn: false,
    sorcery: true,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(0),
                ..ActivationCost::ZERO
            },
            program: &[Instruction::Proliferate(AmountValue::Fixed(1))],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-12),
                ..ActivationCost::ZERO
            },
            program: &[Instruction::ExtraTurn {
                power_up_prohibited: false,
            }],
            ..LOYALTY
        },
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Noncreature,
            ordinal: None,
        },
        targets: one(TargetRule::PERMANENT),
        program: &[Instruction::ChooseTargetExistingCounterKindToPut],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ControlledPlaneswalkerActivation(0),
            StaticAbilityFragment::ControlledPlaneswalkerActivation(1),
        ],
    }],
    ..CardRules::EMPTY
};
