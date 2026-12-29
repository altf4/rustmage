const REDUCTION: SpellReduction = SpellReduction {
    source_only: false,
    filter: CastFilter::Creature,
    amount: SpellReductionAmount::Fixed(1),
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};
const STATIC_GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::CostReduction(REDUCTION)],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: STATIC_GROUPS,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_OTHER_CREATURE_ENTERS,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::DamageToEventObject {
                amount: AmountValue::Fixed(2),
                remember_subtype: Some("Dinosaur"),
            },
            Instruction::IfDealtDamageToRememberedPermanent { skip: 1 },
            Instruction::grow(Subject::Source, 2, 0),
        ],
    }],
    ..CardRules::EMPTY
};
