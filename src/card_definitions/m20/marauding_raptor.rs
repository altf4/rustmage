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
    fragments: &[StaticAbilityFragment::CostReduction(0, REDUCTION)],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: STATIC_GROUPS,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OtherCreatureEntersYou,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::DamageToEventObjectRememberSubtype {
                amount: 2,
                subtype: "Dinosaur",
            },
            Instruction::IfDealtDamageToRememberedPermanent { skip: 1 },
            Instruction::Grow {
                subject: Subject::Source,
                power: 2,
                toughness: 0,
            },
        ],
    }],
    extras: &CardExtras {
        static_ability_groups: STATIC_GROUPS,
        cost_reductions: &[REDUCTION],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
