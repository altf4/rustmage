const LOYALTY: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::loyalty(0),
            program: &[Instruction::Proliferate(AmountValue::Fixed(1))],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-12),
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
