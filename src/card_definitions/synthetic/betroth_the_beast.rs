pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_CREATURE),
        &[Instruction::CreateRole {
            token: Card(5319),
            subject: Subject::Targets,
        }],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(392)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
