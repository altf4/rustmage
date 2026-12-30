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
        cost_alternatives: &[ManaCost::with_symbols(
            3,
            &[ChoiceColor::White, ChoiceColor::Red, ChoiceColor::Red],
        )],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
