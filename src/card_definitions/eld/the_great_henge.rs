const REDUCTION: SpellReduction = SpellReduction {
    source_only: true,
    filter: CastFilter::Any,
    turn: CostTurn::Any,
    guard: StepGuard::Always,
    amount: SpellReductionAmount::CreaturePower {
        filter: CreatureFilter::YOURS,
        greatest: true,
    },
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(REDUCTION)],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::AddMana(ManaProduction::Fixed([0, 0, 0, 0, 2, 0])),
            Instruction::gain_life(2),
        ],
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: false,
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::FilteredEntersYou(EntryPredicate::NontokenCreature),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::put_counters(Subject::Entering, CounterKind::PlusOne, 1),
            Instruction::draw(1),
        ],
    }],
    ..CardRules::EMPTY
};
