const INCUBATE: Instruction = Instruction::CreateTokensEnteringWithCounters {
    token: Card::from_catalogue_id(6068),
    amount: 1,
    kind: CounterKind::PlusOne,
    counters: AmountValue::Fixed(2),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[CreatureFilter {
                relation: 0,
                other: false,
                subtype: Some("Phyrexian"),
                keyword: Keywords::NONE,
                attacking: false,
                tokens: None,
                artifact: false,
            }],
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        }],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[INCUBATE],
    }],
    ..CardRules::EMPTY
};
