pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[Instruction::DamageBattlefieldAndTargets {
                filters: &[BattlefieldFilter {
                    kinds: 1,
                    relation: -1,
                    nonland: false,
                    tapped: None,
                    without: Keywords::FLYING,
                    subtype: None,
                    max_mana: u32::MAX,
                }],
                players: None,
                amount: 1,
                target_amount: 0,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: &[Instruction::AddMana(ManaProduction::Fixed([
                0, 0, 0, 2, 0, 0,
            ]))],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::SacrificeAndCount,
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter {
                        subtype: Some("Mountain"),
                        ..SacrificeFilter::ANY
                    },
                    amount: AmountValue::Fixed(1),
                    optional_skip: None,
                },
                Instruction::IfAmountAtLeast {
                    value: AmountValue::MovedCount,
                    minimum: 1,
                    skip: 1,
                },
                Instruction::DamageBattlefieldAndTargets {
                    filters: &[BattlefieldFilter {
                        kinds: 1,
                        relation: -1,
                        nonland: false,
                        tapped: None,
                        without: Keywords::NONE,
                        subtype: None,
                        max_mana: u32::MAX,
                    }],
                    players: None,
                    amount: 3,
                    target_amount: 0,
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
