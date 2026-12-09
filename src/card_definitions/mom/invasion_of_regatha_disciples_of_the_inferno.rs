// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        transforming_double_face: true,
        battle_defense: 5,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Union(&[
                TargetRule::Player {
                    opponent_only: true,
                },
                TargetRule::Filtered {
                    base: &TargetRule::Filtered {
                        base: &object(0),
                        predicate: &TargetPredicate::Kinds(256),
                    },
                    predicate: &TargetPredicate::OtherThanSource,
                },
            ])),
            TargetSpec {
                rule: TargetRule::Creature,
                min: 0,
                max: 1,
            },
        ]),
        program: &[Instruction::DamageByGroup { first: 4, other: 1 }],
    }],
    ..CardRules::EMPTY
};
