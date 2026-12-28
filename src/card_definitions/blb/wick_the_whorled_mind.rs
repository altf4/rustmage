const SNAIL: SacrificeFilter = SacrificeFilter {
    subtype: Some("Snail"),
    ..SacrificeFilter::ANY
};
const SNAIL_PRESENT: StepGuard = StepGuard::Expression {
    value: StatValue::Count(CountFilter {
        zone: CountZone::Battlefield,
        relation: 0,
        kind: 0,
        exclude: 0,
        subtype: Some("Snail"),
        basic: false,
        other: false,
        cards_only: false,
    }),
    minimum: Some(1),
    maximum: None,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PermanentEntersYou {
            kinds: 0,
            nontoken: false,
            subtype: Some("Rat"),
            include_source: true,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::If {
                guard: SNAIL_PRESENT,
                skip: 3,
            },
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::RememberPermanents {
                    require_battlefield_source: false,
                },
                players: PlayerSet::Controller,
                filter: SNAIL,
                amount: AmountValue::Fixed(1),
                optional_skip: None,
            },
            Instruction::PutRememberedPermanentCounters {
                kind: CounterKind::PlusOne,
                amount: AmountValue::Fixed(1),
            },
            Instruction::Skip(1),
            Instruction::create_tokens(Card(5621), 1),
        ],
    }],
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            colored: [0, 1, 1, 1, 0, 0],
            mana_component: true,
            additional: Some(AdditionalCost::sacrifice(SNAIL)),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::DamagePlayers(PlayerSet::Opponent, AmountValue::SacrificeCostPower),
            Instruction::Draw(PlayerSet::Controller, AmountValue::SacrificeCostPower),
        ],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
