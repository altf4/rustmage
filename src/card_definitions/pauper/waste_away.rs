pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::Grow {
            subject: Subject::Targets,
            power: -5,
            toughness: -5,
        }],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::DISCARD),

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
