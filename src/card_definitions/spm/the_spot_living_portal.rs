// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::Groups(&[
                TargetSpec::up_to(1, TargetRule::NONLAND_PERMANENT),
                TargetSpec::up_to(
                    1,
                    TargetRule::Object(ObjectTarget {
                        kinds: PERMANENT_KINDS,
                        nonland: true,
                        ..ObjectTarget::GRAVEYARD
                    }),
                ),
            ]),
            program: &[Instruction::all_targets(TargetMove::ExileLinked)],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: TargetPlan::NONE,
            program: &[Instruction::BottomDepartedSourceAndReturnLinkedExile],
        },
    ],
    ..CardRules::EMPTY
};
