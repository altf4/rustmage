pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::Multiple {
                    value: &AmountValue::Stat(StatValue::ControllerForetoldCards),
                    factor: 2,
                },
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::Fixed([1, 1, 0, 0, 0, 0]),
                quality: &ManaQuality::restricted(ManaRestriction::ForetellOrSpellWithForetell),
            })],
        ),
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: one(TargetRule::Filtered {
                base: &TargetRule::in_your_graveyard(0),
                predicate: &TargetPredicate::HasForetell,
            }),
            program: &[Instruction::RETURN_TO_HAND],
        },
    ],
    ..CardRules::EMPTY
};
