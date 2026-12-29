pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[Instruction::damage_group(
                BattlefieldGroup::Matching(&[BattlefieldFilter {
                    without: Keywords::FLYING,
                    ..BattlefieldFilter::CREATURE
                }]),
                AmountValue::Fixed(1),
            )],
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
                Instruction::damage_group(BattlefieldGroup::CREATURES, AmountValue::Fixed(3)),
            ],
        },
    ],
    ..CardRules::EMPTY
};
