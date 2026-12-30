pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::sacrifice(
                PlayerSet::Opponent,
                SacrificeFilter {
                    kinds: CREATURE_KIND | PLANESWALKER_KIND,
                    ..SacrificeFilter::ANY
                },
                1,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::discard_from(
                PlayerSet::Opponent,
                AmountValue::Fixed(1),
            )],
        ),
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: one(TargetRule::graveyard(
                CREATURE_KIND | PLANESWALKER_KIND,
                TargetRelation::Any,
            )),
            program: &[Instruction::return_targets(ReturnSpec::YOUR_CONTROL)],
        },
    ],
    ..CardRules::EMPTY
};
