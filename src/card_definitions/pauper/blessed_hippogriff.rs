pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::Attacking,
            },
            predicate: &TargetPredicate::WithoutKeyword(Keywords::FLYING),
        }),
        program: &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::FLYING,
        }],
    }],
    extras: &CardExtras {
        adventure_identity: Some("Blessed Hippogriff // Tyr's Blessing"),
        adventure_spell: Some(Card(16525)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
