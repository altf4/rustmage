pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[Instruction::Grow {
            subject: Subject::Targets,
            power: -3,
            toughness: -3,
        }],
    ),
    extras: &CardExtras {
        convoke: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
