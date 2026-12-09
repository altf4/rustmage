const INCUBATE: Instruction = Instruction::CreateTokensEnteringWithCounters {
    token: Card::from_catalogue_id(6068),
    amount: 1,
    kind: CounterKind::PlusOne,
    counters: AmountValue::Fixed(2),
};

const ACTIVATION: ActivatedAbility = ActivatedAbility {
    exhaust: false,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    once_per_turn: false,
};

const INCUBATOR: TargetRule = TargetRule::Filtered {
    base: &TargetRule::Filtered {
        base: &TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 0,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        },
        predicate: &TargetPredicate::Subtype("Incubator"),
    },
    predicate: &TargetPredicate::Token,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[INCUBATE],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 5,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: one(INCUBATOR),
        program: &[
            Instruction::TransformTarget,
            Instruction::DoubleCounterKind {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
            },
        ],
        ..ACTIVATION
    }],
    ..CardRules::EMPTY
};
