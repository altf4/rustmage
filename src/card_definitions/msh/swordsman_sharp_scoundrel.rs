// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::other_enters_you(EntryPredicate::subtypes(&["Villain"])),
            targets: TargetPlan::Groups(&[
                TargetSpec::up_to(
                    1,
                    TargetRule::Filtered {
                        base: &TargetRule::your_permanent(ARTIFACT_KIND),
                        predicate: &TargetPredicate::Subtype("Equipment"),
                    },
                ),
                TargetSpec::one(TargetRule::YOUR_CREATURE),
            ]),
            program: &[Instruction::AttachEquipmentByGroups {
                equipment: 0,
                recipient: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::ControlledEquippedCreatureAttacks,
            targets: TargetPlan::NONE,
            program: &[Instruction::connive(Subject::Entering, 1)],
        },
    ],
    ..CardRules::EMPTY
};
