pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::create_tokens(Card::from_catalogue_id(9294), 1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[
                Instruction::GrantControlledSubtypeActivationUntilEndOfTurn {
                    subtype: "Angel",
                    ability: 0,
                },
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::grant_group(
                BattlefieldGroup::Matching(&[BattlefieldFilter {
                    subtype: Some("Angel"),
                    ..BattlefieldFilter::YOURS
                }]),
                Keywords::DOUBLE_STRIKE,
            )],
        ),
    ],
    extras: &CardExtras {
        self_granted_activation_templates: &[0],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::PowerLessThanSourcePower,
        }),
        &[Instruction::DESTROY],
    )],
    ..CardRules::EMPTY
};
