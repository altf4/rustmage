const ABILITY: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost::ZERO,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    targets: TargetPlan::NONE,
    program: &[],
    cycling: false,
    exhaust: false,
    sorcery: false,
    once_per_turn: false,
};

const TYPE_REDUCTION: SpellReduction = SpellReduction {
    source_only: false,
    filter: CastFilter::SourceChosenCardType,
    amount: SpellReductionAmount::Fixed(1),
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(0, TYPE_REDUCTION)],
    }],
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::NonlandNoncreatureCardType),
        cost_reductions: &[TYPE_REDUCTION],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            colored: [1, 1, 0, 0, 0, 0],
            generic: 1,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        program: &[Instruction::BlinkSourceUntilEndStep],
        ..ABILITY
    }],
    ..CardRules::EMPTY
};
