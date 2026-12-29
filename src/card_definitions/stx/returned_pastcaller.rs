pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Union(&[
            TargetRule::in_your_graveyard(INSTANT_OR_SORCERY),
            TargetRule::Filtered {
                base: &TargetRule::in_your_graveyard(0),
                predicate: &TargetPredicate::Subtype("Spirit"),
            },
        ])),
        program: &[Instruction::RETURN_TO_HAND],
    }],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost {
            generic: 3,
            colored: [1, 0, 0, 2, 0, 0],
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
