pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_CREATURE),
        &[Instruction::CreateRole {
            token: Card(5248),
            subject: Subject::Targets,
        }],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(823)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
