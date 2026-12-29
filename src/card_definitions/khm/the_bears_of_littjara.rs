pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card::from_catalogue_id(9297), 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::up_to(
                usize::MAX,
                TargetRule::Filtered {
                    base: &TargetRule::YOUR_CREATURE,
                    predicate: &TargetPredicate::Subtype("Shapeshifter"),
                },
            ),
            program: &[Instruction::SetBaseStatsPermanent {
                subject: Subject::Targets,
                power: Some(4),
                toughness: Some(4),
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::up_to(1, TargetRule::CREATURE_OR_PLANESWALKER),
            program: &[Instruction::PermanentsDealPowerDamageAtLeast {
                filters: &[BattlefieldFilter::YOUR_CREATURE],
                exclude_source: false,
                minimum: 4,
            }],
        },
    ],
    ..CardRules::EMPTY
};
