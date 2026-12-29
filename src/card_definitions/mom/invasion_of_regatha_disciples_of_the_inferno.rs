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
                TargetRule::OPPONENT,
                TargetRule::Filtered {
                    base: &object(BATTLE_KIND),
                    predicate: &TargetPredicate::OtherThanSource,
                },
            ])),
            TargetSpec::up_to(1, TargetRule::CREATURE),
        ]),
        program: &[Instruction::DamageByGroup { first: 4, other: 1 }],
    }],
    ..CardRules::EMPTY
};
