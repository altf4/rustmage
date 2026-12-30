pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::damage_group(
                BattlefieldGroup::CREATURES_WITHOUT_FLYING,
                AmountValue::Fixed(1),
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::AddMana(ManaProduction::colored(
                ChoiceColor::Red,
                2,
            ))],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[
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
        ),
    ],
    ..CardRules::EMPTY
};
