const EQUIPMENT: StatValue = StatValue::Count(CountFilter {
    subtype: Some("Equipment"),
    ..CountFilter::controlled(ARTIFACT_KIND)
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::draw(1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::at_least(EQUIPMENT, 1),
                event: &TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
            },
            &[
                Instruction::MayPayMana {
                    cost: generic(1),
                    skip: 1,
                },
                Instruction::Reflexive { ability: 2 },
            ],
        ),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::Filtered {
                    base: &TargetRule::your_permanent(ARTIFACT_KIND),
                    predicate: &TargetPredicate::Subtype("Equipment"),
                }),
                TargetSpec::one(TargetRule::YOUR_CREATURE),
            ]),
            program: &[Instruction::AttachEquipmentByGroups {
                equipment: 0,
                recipient: 1,
            }],
        },
    ],
    ..CardRules::EMPTY
};
