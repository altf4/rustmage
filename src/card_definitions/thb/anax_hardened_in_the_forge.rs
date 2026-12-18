const DEVOTION: DynamicStats = DynamicStats {
    power: Some(StatExpr {
        value: StatValue::Devotion(ChoiceColor::Red),
        multiplier: 1,
        offset: 0,
    }),
    toughness: None,
};
const SATYRS: &[Instruction] = &[
    Instruction::IfAmountAtLeast {
        value: AmountValue::DeathEventPower,
        minimum: 4,
        skip: 2,
    },
    Instruction::CreateTokens {
        token: Card::from_catalogue_id(10350),
        amount: 2,
        tapped: false,
    },
    Instruction::Skip(1),
    Instruction::CreateTokens {
        token: Card::from_catalogue_id(10350),
        amount: 1,
        tapped: false,
    },
];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(0, DEVOTION)],
    }],
    extras: &CardExtras {
        dynamic_stats: Some(DEVOTION),
        ..CardExtras::EMPTY
    },
    // The nontoken qualification belongs only to the other-creature branch.
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: TargetPlan::NONE,
            program: SATYRS,
        },
        TriggeredAbility {
            condition: TriggerCondition::CreatureDies {
                relation: CastRelation::You,
                other: true,
                nontoken: true,
                subtype: None,
            },
            targets: TargetPlan::NONE,
            program: SATYRS,
        },
    ],
    ..CardRules::EMPTY
};
