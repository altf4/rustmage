pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[Instruction::ExileUntilSourceLeaves(ExileFollowUp::Link(0))],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: one(TargetRule::Filtered {
                base: &TargetRule::PERMANENT,
                predicate: &TargetPredicate::Subtype("Vampire"),
            }),
            program: &[Instruction::ModifyTargetsByLinkedExiledPower(0)],
        },
    ],
    ..CardRules::EMPTY
};
