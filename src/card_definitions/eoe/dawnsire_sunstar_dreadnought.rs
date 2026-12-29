const STATION: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost {
        additional: Some(AdditionalCost {
            kind: EffectChoiceKind::TapPermanents(1),
            filter: SacrificeFilter::OTHER_CREATURE,
        }),
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::PutCounters {
        subject: Subject::Source,
        kind: CounterKind::Charge,
        amount: AmountValue::TappedCostCreaturePower,
    }],
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    exhaust: false,
    cycling: false,
    sorcery: true,
    once_per_turn: false,
};

const BASE: BaseStatSetter = BaseStatSetter {
    power: Some(20),
    toughness: Some(20),
    own_turn: false,
    condition: Some(StatValue::AtLeast {
        value: &StatValue::SourceCounters(CounterKind::Charge),
        minimum: 20,
    }),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::SourceCounterCreature {
                own_turn: false,
                kind: CounterKind::Charge,
                minimum: 20,
                form: SourceCreatureForm::AddCreature,
                subtypes: &[],
                keywords: Keywords::FLYING,
            },
            StaticAbilityFragment::BaseStatSetter(BASE),
        ],
    }],
    activated: &[STATION],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::When {
            guard: StepGuard::at_least(StatValue::SourceCounters(CounterKind::Charge), 10),
            event: &TriggerCondition::YouAttack,
        },
        targets: TargetPlan::up_to(1, TargetRule::CREATURE_OR_PLANESWALKER),
        program: &[Instruction::damage(100)],
    }],
    ..CardRules::EMPTY
};
