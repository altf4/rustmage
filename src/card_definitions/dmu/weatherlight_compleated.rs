const PHYRESIS_BASE: BaseStatSetter = BaseStatSetter {
    power: Some(5),
    toughness: Some(5),
    own_turn: false,
    condition: Some(StatValue::AtLeast {
        value: &StatValue::SourceCounters(CounterKind::Phyresis),
        minimum: 4,
    }),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureDies {
            relation: CastRelation::You,
            other: false,
            nontoken: false,
            subtype: None,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::Phyresis,
                amount: 1,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::SourceCounterQuantity(CounterKind::Phyresis),
                minimum: 7,
                skip: 2,
            },
            Instruction::Draw(PlayerSet::Controller, 1),
            Instruction::Skip(1),
            Instruction::Scry(1),
        ],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::SourceCounterCreature {
                own_turn: false,
                kind: CounterKind::Phyresis,
                minimum: 4,
                form: SourceCreatureForm::AddCreature,
                subtypes: &["Phyrexian"],
                keywords: Keywords::NONE,
            },
            StaticAbilityFragment::BaseStatSetter(0, PHYRESIS_BASE),
        ],
    }],
    extras: &CardExtras {
        base_stat_setter: Some(PHYRESIS_BASE),
        vehicle_stats: Some(Stats {
            power: 5,
            toughness: 5,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
