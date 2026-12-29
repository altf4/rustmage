pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            0,
            TargetPlan::NONE,
            &[Instruction::Proliferate(AmountValue::Fixed(1))],
        ),
        ActivatedAbility::loyalty(
            -12,
            TargetPlan::NONE,
            &[Instruction::ExtraTurn {
                power_up_prohibited: false,
            }],
        ),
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
