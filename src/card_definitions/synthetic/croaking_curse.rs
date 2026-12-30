pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::Tap(Subject::Targets),
            Instruction::CreateRole {
                token: Card(5263),
                subject: Subject::Targets,
            },
        ],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(4849)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
