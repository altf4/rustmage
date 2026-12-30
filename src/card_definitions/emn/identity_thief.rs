// Typed rules from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::OtherThanSource,
            },
            predicate: &TargetPredicate::Nontoken,
        }),
        program: &[
            Instruction::may(1),
            Instruction::ExileTargetCopyOntoSourceUntilCleanup,
        ],
    }],
    ..CardRules::EMPTY
};
