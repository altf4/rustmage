pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[Instruction::sacrifice(
                PlayerSet::Opponent,
                SacrificeFilter {
                    kinds: 1 | PLANESWALKER_KIND as u8,
                    ..SacrificeFilter::ANY
                },
                1,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: &[Instruction::Discard(
                PlayerSet::Opponent,
                AmountValue::Fixed(1),
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: one(TargetRule::graveyard(
                1 | PLANESWALKER_KIND,
                TargetRelation::Any,
            )),
            program: &[Instruction::return_targets(ReturnSpec::YOUR_CONTROL)],
        },
    ],
    ..CardRules::EMPTY
};
