pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(8, 8),
    keywords: Keywords::TRAMPLE.union(Keywords::HASTE),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::CreateTokens {
                players: PlayerSet::Targeted,
                token: Card(10344),
                amount: AmountValue::Fixed(3),
                tapped: false,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::SacrificeCreatureCost {
                        except_subtype: None,
                    },
                    players: PlayerSet::Opponent,
                    filter: SacrificeFilter::CREATURE,
                    amount: AmountValue::Fixed(1),
                    optional_skip: Some(0),
                },
                Instruction::IfAmountAtLeast {
                    value: AmountValue::MovedCount,
                    minimum: 1,
                    skip: 3,
                },
                Instruction::Tap(Subject::Source),
                Instruction::gain_life(3),
                Instruction::draw(1),
            ],
        },
    ],
    ..CardRules::EMPTY
};
