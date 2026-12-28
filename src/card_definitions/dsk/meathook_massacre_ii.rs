const RETURN_WITH_FINALITY: Instruction =
    Instruction::ReturnFromDeath(ReturnSpec::YOUR_CONTROL.with_counter(CounterKind::Finality, 1));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::ChooseObjects {
                kind: EffectChoiceKind::Sacrifice,
                players: PlayerSet::Each,
                filter: SacrificeFilter::CREATURE,
                amount: AmountValue::ChosenX,
                optional_skip: None,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::ReturnDeath(ReturnDeathFilter::Creature(
                CastRelation::You,
            )),
            targets: TargetPlan::NONE,
            program: &[Instruction::may_pay_life(3, 1), RETURN_WITH_FINALITY],
        },
        TriggeredAbility {
            condition: TriggerCondition::ReturnDeath(ReturnDeathFilter::Creature(
                CastRelation::Opponent,
            )),
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayPayLife {
                    payer: LifePayer::EventPlayer,
                    amount: AmountValue::Fixed(3),
                    skip: 1,
                },
                Instruction::Skip(1),
                RETURN_WITH_FINALITY,
            ],
        },
    ],
    extras: &CardExtras {
        x_symbols: 2,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
