const RAT_BONUS: ScalingModifier = ScalingModifier::source(
    StatValue::Count(CountFilter {
        subtype: Some("Rat"),
        other: true,
        ..CountFilter::controlled(0)
    }),
    1,
    0,
);
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::ScalingModifier(RAT_BONUS)],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::InterveningIf {
                guard: StepGuard::Expression {
                    value: StatValue::GRAVEYARD_CARDS,
                    minimum: Some(7),
                    maximum: None,
                },
                event: &TriggerCondition::attack_with(1, AttackerFilter::Subtype("Rat")),
            },
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayCosts {
                costs: &[ResolutionCost {
                    mana: ManaCost {
                        colored: [0, 0, 1, 0, 0, 0],
                        generic: 2,
                    },
                    ..ResolutionCost::FREE
                }],
                skip: 1,
            },
            Instruction::ReturnSourceTappedAttacking,
        ],
    }],
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
