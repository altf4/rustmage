pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::REACH,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::may_sacrifice(SacrificeFilter::OTHER_CREATURE, 1),
                Instruction::Reflexive { ability: 1 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::NONLAND_PERMANENT),
            program: &[Instruction::DESTROY],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::may_if(OptionalCondition::CanGainLife, 2),
                Instruction::GainLife(
                    PlayerSet::Controller,
                    AmountValue::Stat(StatValue::Count(CountFilter::in_your_graveyard(
                        CREATURE_KIND,
                    ))),
                ),
                Instruction::ExileDepartedSource,
            ],
        },
    ],
    ..CardRules::EMPTY
};
