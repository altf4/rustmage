pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[Instruction::damage_amount(AmountValue::Stat(
                StatValue::Count(CountFilter {
                    exclude: CREATURE_KIND | LAND_KIND,
                    ..CountFilter::in_your_graveyard(0)
                }),
            ))],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::grow_group(
                BattlefieldGroup::Creatures(&[CreatureFilter::YOURS.with_subtype("Wizard")]),
                1,
                0,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::grow_group(
                BattlefieldGroup::Creatures(&[CreatureFilter::YOURS.with_subtype("Wizard")]),
                1,
                0,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
