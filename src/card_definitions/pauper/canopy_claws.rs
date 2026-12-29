pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::RemoveKeywords {
            subject: Subject::Targets,
            keywords: Keywords::FLYING,
        }],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(0, &[ChoiceColor::Green])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
