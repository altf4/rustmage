pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_CREATURE),
        &[Instruction::CreateRole {
            token: Card(5330),
            subject: Subject::Targets,
        }],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(1497)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
