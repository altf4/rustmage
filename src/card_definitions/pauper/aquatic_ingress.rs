pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Creature,
            min: 0,
            max: 2,
        }),
        &[
            Instruction::Grow {
                subject: Subject::Targets,
                power: 1,
                toughness: 0,
            },
            Instruction::CannotBeBlockedThisTurn(Subject::Targets),
        ],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(16550)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
