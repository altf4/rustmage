// Typed rules from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 7),
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCast,
        targets: one(TargetRule::Union(&[
            TargetRule::Filtered {
                base: &TargetRule::in_your_graveyard(CREATURE_KIND),
                predicate: &TargetPredicate::Subtype("Angel"),
            },
            TargetRule::Filtered {
                base: &TargetRule::in_your_graveyard(CREATURE_KIND),
                predicate: &TargetPredicate::Subtype("Human"),
            },
        ])),
        program: &[
            Instruction::may(1),
            Instruction::return_targets(ReturnSpec::OWNER),
        ],
    }],
    ..CardRules::EMPTY
};
