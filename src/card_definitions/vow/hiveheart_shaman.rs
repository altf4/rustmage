pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::May { skip: 1 },
            Instruction::Search(SearchSpec {
                filter: SearchFilter::BasicLandWithoutControlledLandType,
                maximum: 1,
                destination: SearchDestination::Battlefield,
                tapped: false,
                reveal: false,
            }),
        ],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 5,
            colored: [0, 0, 0, 0, 1, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        once_per_turn: false,
        sorcery: true,
        exhaust: false,
        cycling: false,
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokensThenCounters {
            token: Card::from_catalogue_id(5249),
            amount: 1,
            kind: CounterKind::PlusOne,
            counters: AmountValue::Stat(StatValue::ControllerDomain),
        }],
    }],
    ..CardRules::EMPTY
};
