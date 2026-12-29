// Directly authored from full Oracle, pinned Java and CR608.2h damage LKI.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::TRAMPLE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::Groups(&[
                TargetSpec::up_to(
                    usize::MAX,
                    TargetRule::Filtered {
                        base: &TargetRule::your_permanent(ARTIFACT_KIND),
                        predicate: &TargetPredicate::Subtype("Equipment"),
                    },
                ),
                TargetSpec::one(TargetRule::YOUR_CREATURE),
            ]),
            program: &[Instruction::AttachEquipmentGroupsReflexive {
                equipment: 0,
                recipient: 1,
                ability: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::up_to(1, TargetRule::CREATURE),
            program: &[Instruction::DamageByObject {
                actor: DamageActor::EventPower,
                players: None,
            }],
        },
    ],
    ..CardRules::EMPTY
};
