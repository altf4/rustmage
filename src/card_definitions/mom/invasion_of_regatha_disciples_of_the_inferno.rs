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
                TargetRule::Object(ObjectTarget {
                    kinds: BATTLE_KIND,
                    other: true,
                    ..ObjectTarget::ANY
                }),
            ])),
            TargetSpec::up_to(1, TargetRule::CREATURE),
        ]),
        program: &[Instruction::DamageByGroup { first: 4, other: 1 }],
    }],
    ..CardRules::EMPTY
};
