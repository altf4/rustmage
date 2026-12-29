// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(&[
            SpellMode {
                text: "Destroy target creature that was dealt damage this turn.",
                targets: one(TargetRule::Filtered {
                    base: &TargetRule::CREATURE,
                    predicate: &TargetPredicate::Damaged,
                }),
                program: &[Instruction::DESTROY],
            },
            SpellMode {
                text: "Exile up to two target cards from a single graveyard.",
                targets: TargetPlan::up_to(
                    2,
                    TargetRule::Grouped {
                        base: &TargetRule::graveyard(0, TargetRelation::Any),
                        constraint: TargetGroupConstraint::SameGraveyard,
                    },
                ),
                program: &[Instruction::EXILE],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
