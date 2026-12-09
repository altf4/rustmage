// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::creature_you_control()),
            TargetSpec::one(TargetRule::Grouped {
                base: &TargetRule::Union(&[
                    object(1 | 64),
                    TargetRule::Filtered {
                        base: &object(0),
                        predicate: &TargetPredicate::Kinds(256),
                    },
                ]),
                constraint: TargetGroupConstraint::OtherThanGroup(0),
            }),
        ]),
        &[Instruction::CreaturePowerDamageAny {
            source: 0,
            recipient: 1,
        }],
    ),
    ..CardRules::EMPTY
};
