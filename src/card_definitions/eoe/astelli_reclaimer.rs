pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        warp: Some(&WarpSpec::fixed(ManaCost {
            generic: 2,
            colored: [1, 0, 0, 0, 0, 0],
        })),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::ManaValueAtMost {
            base: &TargetRule::Filtered {
                base: &TargetRule::Object(ObjectTarget {
                    kinds: PERMANENT_KINDS,
                    nonland: true,
                    ..ObjectTarget::YOUR_GRAVEYARD
                }),
                predicate: &TargetPredicate::WithoutKinds(CREATURE_KIND),
            },
            amount: AmountValue::ManaSpent,
            maximum: None,
        }),
        program: &[Instruction::return_targets(ReturnSpec::OWNER)],
    }],
    ..CardRules::EMPTY
};
