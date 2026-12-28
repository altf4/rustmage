pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::GrowCreaturesScaled {
                filter: CreatureFilter::ANY,
                excluding_subtype: None,
                amount: AmountValue::ChosenX,
                power: -1,
                toughness: -1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::CreatureDies {
                relation: CastRelation::You,
                other: false,
                nontoken: false,
                subtype: None,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::LoseLife(
                PlayerSet::Opponent,
                AmountValue::Fixed(1),
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::CreatureDies {
                relation: CastRelation::Opponent,
                other: false,
                nontoken: false,
                subtype: None,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::gain_life(1)],
        },
    ],
    ..CardRules::EMPTY
};
